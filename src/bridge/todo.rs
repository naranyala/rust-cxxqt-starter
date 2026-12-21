use crate::app::todo::TodoList;
use crate::bridge::store::SettingsStore;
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
        #[qproperty(i32, count)]
        type TodoModel = super::TodoModelRust;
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
        #[qinvokable]
        #[cxx_name = "addTodo"]
        fn add_todo(self: Pin<&mut TodoModel>, text: QString);

        #[qinvokable]
        #[cxx_name = "removeTodo"]
        fn remove_todo(self: Pin<&mut TodoModel>, row: i32);

        #[qinvokable]
        #[cxx_name = "setDone"]
        fn set_done(self: Pin<&mut TodoModel>, row: i32, done: bool);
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

pub struct TodoModelRust {
    count: i32,
    todos: TodoList,
    store: SettingsStore,
}

impl Default for TodoModelRust {
    fn default() -> Self {
        let (store, settings) = SettingsStore::load();
        let todos = TodoList::new(settings.todos);
        Self {
            count: i32::try_from(todos.len()).unwrap_or(i32::MAX),
            todos,
            store,
        }
    }
}

impl qobject::TodoModel {
    pub fn data(&self, index: &QModelIndex, role: i32) -> QVariant {
        let Some(todo) = self.todos.todos().get(index.row() as usize) else {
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

    pub fn row_count(&self, _parent: &QModelIndex) -> i32 {
        i32::try_from(self.todos.len()).unwrap_or(i32::MAX)
    }

    pub fn add_todo(mut self: Pin<&mut Self>, text: QString) {
        let text = text.to_string();
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return;
        }
        let Ok(row) = i32::try_from(self.as_ref().rust().todos.len()) else {
            return;
        };
        unsafe {
            self.as_mut()
                .begin_insert_rows(&QModelIndex::default(), row, row);
        }
        let added = self.as_mut().rust_mut().todos.add(trimmed);
        unsafe {
            self.as_mut().end_insert_rows();
        }
        if !added {
            return;
        }
        self.as_mut().set_count(row.saturating_add(1));
        self.persist();
    }

    pub fn remove_todo(mut self: Pin<&mut Self>, row: i32) {
        if row < 0 {
            return;
        }
        let row = row as usize;
        let count = self.as_ref().rust().todos.len();
        if row >= count {
            return;
        }
        let Ok(row_i32) = i32::try_from(row) else {
            return;
        };
        unsafe {
            self.as_mut()
                .begin_remove_rows(&QModelIndex::default(), row_i32, row_i32);
        }
        let removed = self.as_mut().rust_mut().todos.remove(row);
        unsafe {
            self.as_mut().end_remove_rows();
        }
        if !removed {
            return;
        }
        let new_count = self.as_ref().rust().todos.len();
        self.as_mut()
            .set_count(i32::try_from(new_count).unwrap_or(i32::MAX));
        self.persist();
    }

    pub fn set_done(mut self: Pin<&mut Self>, row: i32, done: bool) {
        if row < 0 {
            return;
        }
        let changed = self.as_mut().rust_mut().todos.set_done(row as usize, done);
        if !changed {
            return;
        }
        let model_index = self.index(row, 0, &QModelIndex::default());
        let mut roles = QVector::<i32>::default();
        roles.append(qobject::TodoRole::Done.repr + ROLE_OFFSET);
        self.as_mut()
            .data_changed(&model_index, &model_index, &roles);
        self.persist();
    }

    fn persist(self: Pin<&mut Self>) {
        let todos = self.as_ref().rust().todos.todos().to_vec();
        let store = self.as_ref().rust().store.clone();
        store.update(|settings| settings.todos = todos);
    }
}
