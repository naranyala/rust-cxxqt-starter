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
        #[qproperty(QList_QVariant, results)]
        type LauncherModel = super::LauncherModelRust;

        #[qsignal]
        #[cxx_name = "queryChanged"]
        fn query_changed(self: Pin<&mut LauncherModel>);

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

fn build_results(query: &str) -> QList<QVariant> {
    let mut results = QList::<QVariant>::default();
    for project in launcher::search(query) {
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
        results.append(QVariant::from(&entry));
    }
    results
}

impl qobject::LauncherModel {
    pub fn set_query(mut self: Pin<&mut Self>, query: QString) {
        if self.as_ref().query == query {
            return;
        }
        let text = query.to_string();
        let results = build_results(&text);
        self.as_mut().rust_mut().query = query;
        self.as_mut().set_results(results);
        self.as_mut().query_changed();
    }
}
