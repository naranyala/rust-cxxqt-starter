//! Launcher QObject bridge, driven by `crate::reactive`.
//!
//! `Signal<String>` holds the query. A `Computed<Vec<Project>>` derives the
//! fuzzy-ranked results, a view effect publishes a `LauncherView` snapshot, and
//! `sync()` converts only real query/result transitions into Qt property changes.

use crate::app::launcher::{self, Project};
use crate::bridge::reactive_adapter::ReactiveView;
use crate::reactive::{Runtime, Signal};
use core::pin::Pin;
use cxx_qt::CxxQtType;
use cxx_qt_lib::{QList, QMap, QMapPair_QString_QVariant, QString, QVariant};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qlist.h");
        type QList_QVariant = cxx_qt_lib::QList<cxx_qt_lib::QVariant>;
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, query, READ, WRITE = set_query, NOTIFY = query_changed)]
        #[qproperty(QList_QVariant, results, READ, NOTIFY = results_changed)]
        type LauncherModel = super::LauncherModelRust;

        #[qsignal]
        #[cxx_name = "queryChanged"]
        fn query_changed(self: Pin<&mut LauncherModel>);

        #[qsignal]
        #[cxx_name = "resultsChanged"]
        fn results_changed(self: Pin<&mut LauncherModel>);

        #[qinvokable]
        #[cxx_name = "setQuery"]
        fn set_query(self: Pin<&mut LauncherModel>, query: QString);
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LauncherView {
    query: String,
    results: Vec<Project>,
}

pub struct LauncherModelRust {
    query: QString,
    results: QList<QVariant>,
    cached: LauncherView,
    rt: Runtime,
    query_signal: Signal<String>,
    view: ReactiveView<LauncherView>,
}

impl Default for LauncherModelRust {
    fn default() -> Self {
        let rt = Runtime::new();
        let query_signal = rt.signal(String::new());
        let results_computed = rt.computed({
            let query = query_signal.clone();
            move |_| launcher::search(&query.get())
        });
        let view = ReactiveView::from_project(&rt, {
            let (query_signal, results_computed) = (query_signal.clone(), results_computed.clone());
            move |_| LauncherView {
                query: query_signal.get(),
                results: results_computed.get(),
            }
        });
        let initial = view.get();
        Self {
            query: QString::from(&initial.query),
            results: build_results(&initial.results),
            cached: initial,
            rt,
            query_signal,
            view,
        }
    }
}

fn project_to_qvariant(project: Project) -> QVariant {
    let mut entry = QMap::<QMapPair_QString_QVariant>::default();
    entry.insert(
        QString::from("id"),
        QVariant::from(&QString::from(project.id())),
    );
    entry.insert(
        QString::from("title"),
        QVariant::from(&QString::from(project.title())),
    );
    entry.insert(
        QString::from("description"),
        QVariant::from(&QString::from(project.description())),
    );
    QVariant::from(&entry)
}

fn build_results(projects: &[Project]) -> QList<QVariant> {
    let mut results = QList::<QVariant>::default();
    for &project in projects {
        results.append(project_to_qvariant(project));
    }
    results
}

impl qobject::LauncherModel {
    pub fn set_query(mut self: Pin<&mut Self>, query: QString) {
        let next = query.to_string();
        let changed = self
            .as_ref()
            .rust()
            .rt
            .batch(|| self.as_ref().rust().query_signal.set(next));
        if changed {
            self.as_mut().sync();
        }
    }

    /// Emit only the Qt property signals whose published values changed.
    fn sync(mut self: Pin<&mut Self>) {
        let next = self.as_ref().rust().view.get();
        let previous = self.as_ref().rust().cached.clone();
        if previous.query != next.query {
            self.as_mut().rust_mut().query = QString::from(&next.query);
            self.as_mut().query_changed();
        }
        if previous.results != next.results {
            self.as_mut().rust_mut().results = build_results(&next.results);
            self.as_mut().results_changed();
        }
        self.as_mut().rust_mut().cached = next;
    }
}
