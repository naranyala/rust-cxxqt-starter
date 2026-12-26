//! Todo `QAbstractListModel` bridge, driven by `crate::reactive`.
//!
//! `Signal<TodoList>` holds the domain state. Computed row count and a view
//! effect publish a `TodoView` snapshot; an effect persists real changes. The
//! Qt list-model notifications are derived by diffing the cached Qt rows
//! against the published snapshot, so every `begin/end` pair stays balanced.

use crate::app::settings::Todo;
use crate::app::todo::TodoList;
use crate::bridge::reactive_adapter::{ReactiveView, apply_state};
use crate::bridge::store::SettingsStore;
use crate::reactive::{Runtime, Signal};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{
    QByteArray, QHash, QHashPair_i32_QByteArray, QModelIndex, QString, QVariant, QVector,
};

const ROLE_OFFSET: i32 = 256;

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++Qt" {
        include!(<QtCore/QAbstractListModel>);
        #[qobject]
        type QAbstractListModel;
    }

    unsafe extern "C++" {
        include!("cxx-qt-lib/qhash.h");
        type QHash_i32_QByteArray = cxx_qt_lib::QHash<cxx_qt_lib::QHashPair_i32_QByteArray>;
        include!("cxx-qt-lib/qmodelindex.h");
        type QModelIndex = cxx_qt_lib::QModelIndex;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
        include!("cxx-qt-lib/qvariant.h");
        type QVariant = cxx_qt_lib::QVariant;
        include!("cxx-qt-lib/qvector.h");
        type QVector_i32 = cxx_qt_lib::QVector<i32>;
    }

    #[qenum(TodoModel)]
    enum TodoRole {
        Text,
        Done,
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QAbstractListModel]
        #[qproperty(i32, count, READ, NOTIFY = count_changed)]
        type TodoModel = super::TodoModelRust;

        #[qsignal]
        #[cxx_name = "countChanged"]
        fn count_changed(self: Pin<&mut TodoModel>);
    }

    extern "RustQt" {
        #[qinvokable]
        #[cxx_override]
        fn data(self: &TodoModel, index: &QModelIndex, role: i32) -> QVariant;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "roleNames"]
        fn role_names(self: &TodoModel) -> QHash_i32_QByteArray;

        #[qinvokable]
        #[cxx_override]
        #[cxx_name = "rowCount"]
        fn row_count(self: &TodoModel, parent: &QModelIndex) -> i32;
    }

    extern "RustQt" {
        /// Add a task. Returns `true` when a non-empty task was inserted.
        #[qinvokable]
        #[cxx_name = "addTodo"]
        fn add_todo(self: Pin<&mut TodoModel>, text: QString) -> bool;

        /// Remove a task by row. Returns `true` when a task was removed.
        #[qinvokable]
        #[cxx_name = "removeTodo"]
        fn remove_todo(self: Pin<&mut TodoModel>, row: i32) -> bool;

        /// Set completion state. Returns `true` when the state changed.
        #[qinvokable]
        #[cxx_name = "setDone"]
        fn set_done(self: Pin<&mut TodoModel>, row: i32, done: bool) -> bool;
    }

    unsafe extern "RustQt" {
        #[inherit]
        #[qsignal]
        #[cxx_name = "dataChanged"]
        fn data_changed(
            self: Pin<&mut TodoModel>,
            top_left: &QModelIndex,
            bottom_right: &QModelIndex,
            roles: &QVector_i32,
        );
    }

    extern "RustQt" {
        #[inherit]
        #[cxx_name = "beginInsertRows"]
        unsafe fn begin_insert_rows(
            self: Pin<&mut TodoModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        #[inherit]
        #[cxx_name = "endInsertRows"]
        unsafe fn end_insert_rows(self: Pin<&mut TodoModel>);

        #[inherit]
        #[cxx_name = "beginRemoveRows"]
        unsafe fn begin_remove_rows(
            self: Pin<&mut TodoModel>,
            parent: &QModelIndex,
            first: i32,
            last: i32,
        );

        #[inherit]
        #[cxx_name = "endRemoveRows"]
        unsafe fn end_remove_rows(self: Pin<&mut TodoModel>);
    }

    unsafe extern "RustQt" {
        #[inherit]
        fn index(self: &TodoModel, row: i32, column: i32, parent: &QModelIndex) -> QModelIndex;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TodoView {
    todos: Vec<Todo>,
    count: i32,
}

pub struct TodoModelRust {
    count: i32,
    todos: Vec<Todo>,
    rt: Runtime,
    state: Signal<TodoList>,
    view: ReactiveView<TodoView>,
}

impl Default for TodoModelRust {
    fn default() -> Self {
        let (store, settings) = SettingsStore::load();
        let rt = Runtime::new();
        let state = rt.signal(TodoList::new(settings.todos));
        let count_value = rt.computed({
            let state = state.clone();
            move |_| i32::try_from(state.get().len()).unwrap_or(i32::MAX)
        });
        let view = ReactiveView::new(
            &rt,
            {
                let (state, count_value) = (state.clone(), count_value.clone());
                move |_| TodoView {
                    todos: state.get().todos().to_vec(),
                    count: count_value.get(),
                }
            },
            {
                let store = store.clone();
                move |view: TodoView| {
                    store.update(|settings| settings.todos = view.todos);
                }
            },
        );
        let initial = view.get();
        Self {
            count: initial.count,
            todos: initial.todos,
            rt,
            state,
            view,
        }
    }
}

impl TodoModelRust {
    fn apply(&self, change: impl FnOnce(&mut TodoList)) -> bool {
        self.rt.batch(|| apply_state(&self.state, change))
    }
}

impl qobject::TodoModel {
    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        // List models have no children; a valid parent means "child of an item".
        if index.parent().is_valid() {
            return QVariant::default();
        }
        let Some(row) = usize::try_from(index.row()).ok() else {
            return QVariant::default();
        };
        let Some(todo) = self.todos.get(row) else {
            return QVariant::default();
        };

        let role = qobject::TodoRole {
            repr: role.wrapping_sub(ROLE_OFFSET),
        };
        match role {
            qobject::TodoRole::Text => QVariant::from(&QString::from(&todo.text)),
            qobject::TodoRole::Done => QVariant::from(&todo.done),
            _ => QVariant::default(),
        }
    }

    pub fn role_names(&self) -> QHash<QHashPair_i32_QByteArray> {
        let mut roles = QHash::<QHashPair_i32_QByteArray>::default();
        roles.insert(
            qobject::TodoRole::Text.repr + ROLE_OFFSET,
            QByteArray::from("text"),
        );
        roles.insert(
            qobject::TodoRole::Done.repr + ROLE_OFFSET,
            QByteArray::from("done"),
        );
        roles
    }

    pub fn row_count(&self, parent: &QModelIndex) -> i32 {
        // Required by the Qt model contract: top-level rows only for a list.
        if parent.is_valid() {
            return 0;
        }
        i32::try_from(self.todos.len()).unwrap_or(i32::MAX)
    }

    pub fn add_todo(self: Pin<&mut Self>, text: QString) -> bool {
        // Normalize at the Qt boundary; domain remains the source of truth.
        let trimmed = text.to_string().trim().to_owned();
        if trimmed.is_empty() {
            return false;
        }
        self.apply(|todos| {
            todos.add(&trimmed);
        })
    }

    pub fn remove_todo(self: Pin<&mut Self>, row: i32) -> bool {
        let Ok(row_usize) = usize::try_from(row) else {
            return false;
        };
        self.apply(|todos| {
            todos.remove(row_usize);
        })
    }

    pub fn set_done(self: Pin<&mut Self>, row: i32, done: bool) -> bool {
        let Ok(row_usize) = usize::try_from(row) else {
            return false;
        };
        self.apply(|todos| {
            todos.set_done(row_usize, done);
        })
    }

    fn apply(mut self: Pin<&mut Self>, change: impl FnOnce(&mut TodoList)) -> bool {
        if self.as_ref().rust().apply(change) {
            self.as_mut().sync();
            true
        } else {
            false
        }
    }

    /// Project the reactive snapshot into balanced Qt list-model notifications.
    fn sync(mut self: Pin<&mut Self>) {
        let next = self.as_ref().rust().view.get();
        let old = self.as_ref().rust().todos.clone();
        let prefix = old
            .iter()
            .zip(&next.todos)
            .take_while(|(a, b)| a == b)
            .count();
        let suffix = old[prefix..]
            .iter()
            .rev()
            .zip(next.todos[prefix..].iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        let old_end = old.len() - suffix;
        let new_end = next.todos.len() - suffix;
        let overlap = (old_end - prefix).min(new_end - prefix);
        let parent = QModelIndex::default();

        // In-place edits (e.g. setDone) emit dataChanged rather than replacing rows.
        let mut roles = QVector::<i32>::default();
        roles.append(qobject::TodoRole::Text.repr + ROLE_OFFSET);
        roles.append(qobject::TodoRole::Done.repr + ROLE_OFFSET);
        for (offset, (before, after)) in old[prefix..]
            .iter()
            .zip(&next.todos[prefix..])
            .take(overlap)
            .enumerate()
        {
            if before != after {
                let row = prefix + offset;
                self.as_mut().rust_mut().todos[row] = after.clone();
                let model_index = self.as_ref().index(row as i32, 0, &parent);
                self.as_mut()
                    .data_changed(&model_index, &model_index, &roles);
            }
        }

        if old_end > prefix + overlap {
            unsafe {
                self.as_mut().begin_remove_rows(
                    &parent,
                    i32::try_from(prefix + overlap).unwrap_or(i32::MAX),
                    i32::try_from(old_end - 1).unwrap_or(i32::MAX),
                );
            }
            self.as_mut()
                .rust_mut()
                .todos
                .drain(prefix + overlap..old_end);
            unsafe {
                self.as_mut().end_remove_rows();
            }
        }
        if new_end > prefix + overlap {
            unsafe {
                self.as_mut().begin_insert_rows(
                    &parent,
                    i32::try_from(prefix + overlap).unwrap_or(i32::MAX),
                    i32::try_from(new_end - 1).unwrap_or(i32::MAX),
                );
            }
            self.as_mut().rust_mut().todos.splice(
                prefix + overlap..prefix + overlap,
                next.todos[prefix + overlap..new_end].iter().cloned(),
            );
            unsafe {
                self.as_mut().end_insert_rows();
            }
        }

        let previous_count = self.as_ref().rust().count;
        self.as_mut().rust_mut().count = next.count;
        if previous_count != next.count {
            self.as_mut().count_changed();
        }
    }
}
