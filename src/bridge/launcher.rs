//! Launcher QObject bridge.
//!
//! Read-only project results derived from `app::launcher::search`. Query updates
//! are deduped to avoid redundant recomputation/signals.

use crate::app::launcher;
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

pub struct LauncherModelRust {
    query: QString,
    results: QList<QVariant>,
}

impl Default for LauncherModelRust {
    fn default() -> Self {
        Self {
            query: QString::default(),
            results: build_results(""),
        }
    }
}

fn project_to_qvariant(project: launcher::Project) -> QVariant {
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

fn build_results(query: &str) -> QList<QVariant> {
    let mut results = QList::<QVariant>::default();
    for project in launcher::search(query) {
        results.append(project_to_qvariant(project));
    }
    results
}

impl qobject::LauncherModel {
    pub fn set_query(mut self: Pin<&mut Self>, query: QString) {
        // Avoid redundant work/signals when QML re-assigns the same query.
        if self.as_ref().rust().query == query {
            return;
        }
        let results = build_results(&query.to_string());
        {
            let mut rust = self.as_mut().rust_mut();
            rust.query = query;
            rust.results = results;
        }
        self.as_mut().query_changed();
        self.as_mut().results_changed();
    }
}
