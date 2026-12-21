#include <QApplication>
#include <QButtonGroup>
#include <QCalendarWidget>
#include <QDialog>
#include <QHBoxLayout>
#include <QLabel>
#include <QLineEdit>
#include <QListWidget>
#include <QPushButton>
#include <QSignalBlocker>
#include <QShortcut>
#include <QStackedWidget>
#include <QToolButton>
#include <QVBoxLayout>
#include <QWidget>
#include <QWizard>
#include <QWizardPage>
#include "monograph_rust_qt/src/qt/event_bridge.cxxqt.h"

// The generated CXX-Qt QObject owns the Rust-facing event boundary.
static monograph::EventBridge* eventBridge = nullptr;

static void sendEvent(int id, int row, const char* text) {
    if (eventBridge) eventBridge->dispatchEvent(id, row, QString::fromUtf8(text));
}

class AccordionWidget : public QWidget {
public:
    QVBoxLayout* column;
    QButtonGroup* group;
    bool exclusive;

    AccordionWidget(QWidget* parent, bool exclusive)
        : QWidget(parent), column(new QVBoxLayout(this)), group(new QButtonGroup(this)), exclusive(exclusive) {
        column->setContentsMargins(0, 0, 0, 0);
        group->setExclusive(false);
    }
};

class ValidatedPage : public QWizardPage {
    int validator;
public:
    explicit ValidatedPage(int validator) : validator(validator) {}
    bool validatePage() override { return !validator || (eventBridge && eventBridge->validateEvent(validator)); }
};

extern "C" void* qt_window(const char* title, int width, int height) {
    auto* window = new QWidget;
    window->setWindowTitle(QString::fromUtf8(title));
    window->resize(width, height);
    auto* layout = new QVBoxLayout(window);
    layout->setContentsMargins(0, 0, 0, 0);
    auto* stack = new QStackedWidget(window);
    stack->setObjectName("pages");
    layout->addWidget(stack);
    return window;
}

extern "C" void* qt_page(void* handle) {
    auto* window = static_cast<QWidget*>(handle);
    auto* stack = window->findChild<QStackedWidget*>("pages");
    auto* page = new QWidget(stack);
    auto* layout = new QVBoxLayout(page);
    layout->setContentsMargins(24, 20, 24, 20);
    layout->setSpacing(10);
    stack->addWidget(page);
    return page;
}

extern "C" void qt_show_page(void* handle, void* page) {
    auto* stack = static_cast<QWidget*>(handle)->findChild<QStackedWidget*>("pages");
    stack->setCurrentWidget(static_cast<QWidget*>(page));
}

extern "C" void* qt_label(void* handle, const char* text, const char* role) {
    auto* page = static_cast<QWidget*>(handle);
    auto* label = new QLabel(QString::fromUtf8(text), page);
    label->setObjectName(QString::fromUtf8(role));
    page->layout()->addWidget(label);
    return label;
}

extern "C" void qt_set_text(void* handle, const char* text) {
    static_cast<QLabel*>(handle)->setText(QString::fromUtf8(text));
}

extern "C" void* qt_button(void* handle, const char* text, int action) {
    auto* page = static_cast<QWidget*>(handle);
    auto* button = new QPushButton(QString::fromUtf8(text), page);
    if (auto* column = qobject_cast<QVBoxLayout*>(page->layout()))
        column->addWidget(button, 0, Qt::AlignLeft);
    else
        page->layout()->addWidget(button);
    QObject::connect(button, &QPushButton::clicked, page,
                     [action]() { sendEvent(action, -1, ""); });
    return button;
}

extern "C" void* qt_row(void* handle) {
    auto* page = static_cast<QWidget*>(handle);
    auto* row = new QWidget(page);
    auto* layout = new QHBoxLayout(row);
    layout->setContentsMargins(0, 0, 0, 0);
    page->layout()->addWidget(row);
    return row;
}

extern "C" void qt_stretch(void* handle) {
    auto* page = static_cast<QWidget*>(handle);
    if (auto* layout = qobject_cast<QBoxLayout*>(page->layout())) layout->addStretch(1);
}

extern "C" void* qt_edit(void* handle, const char* placeholder, int change, int submit) {
    auto* page = static_cast<QWidget*>(handle);
    auto* edit = new QLineEdit(page);
    edit->setPlaceholderText(QString::fromUtf8(placeholder));
    page->layout()->addWidget(edit);
    if (change) {
        QObject::connect(edit, &QLineEdit::textChanged, page, [change](const QString& value) {
            const auto utf8 = value.toUtf8();
            sendEvent(change, -1, utf8.constData());
        });
    }
    if (submit) {
        QObject::connect(edit, &QLineEdit::returnPressed, page,
                         [submit]() { sendEvent(submit, -1, ""); });
    }
    return edit;
}

extern "C" void qt_edit_clear(void* handle) {
    auto* edit = static_cast<QLineEdit*>(handle);
    const QSignalBlocker blocker(edit);
    edit->clear();
}

extern "C" void* qt_list(void* handle, int checkable, int action) {
    auto* page = static_cast<QWidget*>(handle);
    auto* list = new QListWidget(page);
    static_cast<QBoxLayout*>(page->layout())->addWidget(list, 1);
    if (checkable) {
        QObject::connect(list, &QListWidget::itemChanged, page, [list, action](QListWidgetItem* item) {
            sendEvent(action, list->row(item), item->checkState() == Qt::Checked ? "1" : "0");
        });
    } else {
        QObject::connect(list, &QListWidget::itemActivated, page, [list, action](QListWidgetItem* item) {
            sendEvent(action, list->row(item), "");
        });
    }
    return list;
}

extern "C" void qt_list_clear(void* handle) {
    auto* list = static_cast<QListWidget*>(handle);
    const QSignalBlocker blocker(list);
    list->clear();
}

extern "C" void qt_list_add(void* handle, const char* text, int checked) {
    auto* list = static_cast<QListWidget*>(handle);
    const QSignalBlocker blocker(list);
    auto* item = new QListWidgetItem(QString::fromUtf8(text), list);
    if (checked >= 0) {
        item->setFlags(item->flags() | Qt::ItemIsUserCheckable);
        item->setCheckState(checked ? Qt::Checked : Qt::Unchecked);
    }
}

extern "C" int qt_list_row(void* handle) {
    return static_cast<QListWidget*>(handle)->currentRow();
}

extern "C" void qt_list_select_first(void* handle) {
    auto* list = static_cast<QListWidget*>(handle);
    if (list->count()) list->setCurrentRow(0);
}

extern "C" void qt_focus(void* handle) {
    static_cast<QWidget*>(handle)->setFocus();
}

extern "C" void qt_set_enabled(void* handle, int enabled) {
    static_cast<QWidget*>(handle)->setEnabled(enabled != 0);
}

extern "C" void qt_tooltip(void* handle, const char* text) {
    static_cast<QWidget*>(handle)->setToolTip(QString::fromUtf8(text));
}

extern "C" void qt_escape(void* handle, int action) {
    auto* page = static_cast<QWidget*>(handle);
    auto* shortcut = new QShortcut(QKeySequence(Qt::Key_Escape), page);
    shortcut->setContext(Qt::WidgetWithChildrenShortcut);
    QObject::connect(shortcut, &QShortcut::activated, page, [action]() { sendEvent(action, -1, ""); });
}

extern "C" void* qt_calendar(void* handle, const char* date, int action) {
    auto* page = static_cast<QWidget*>(handle);
    auto* calendar = new QCalendarWidget(page);
    const auto selected = QDate::fromString(QString::fromUtf8(date), Qt::ISODate);
    if (selected.isValid()) calendar->setSelectedDate(selected);
    static_cast<QBoxLayout*>(page->layout())->addWidget(calendar, 1);
    QObject::connect(calendar, &QCalendarWidget::selectionChanged, page, [calendar, action]() {
        const auto date = calendar->selectedDate().toString(Qt::ISODate).toUtf8();
        sendEvent(action, -1, date.constData());
    });
    return calendar;
}

extern "C" void qt_calendar_notify(void* handle, int action) {
    const auto date = static_cast<QCalendarWidget*>(handle)->selectedDate().toString(Qt::ISODate).toUtf8();
    sendEvent(action, -1, date.constData());
}

extern "C" int qt_calendar_set_date(void* handle, const char* date) {
    const auto parsed = QDate::fromString(QString::fromUtf8(date), Qt::ISODate);
    if (!parsed.isValid()) return 0;
    static_cast<QCalendarWidget*>(handle)->setSelectedDate(parsed);
    return 1;
}

extern "C" void* qt_accordion(void* handle, int exclusive) {
    auto* parent = static_cast<QWidget*>(handle);
    auto* accordion = new AccordionWidget(parent, exclusive != 0);
    parent->layout()->addWidget(accordion);
    return accordion;
}

extern "C" void* qt_accordion_section(void* handle, const char* title, int expanded) {
    auto* accordion = static_cast<AccordionWidget*>(handle);
    auto* header = new QToolButton(accordion);
    header->setText(QString::fromUtf8(title));
    header->setToolButtonStyle(Qt::ToolButtonTextBesideIcon);
    header->setArrowType(Qt::RightArrow);
    header->setCheckable(true);
    header->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    auto* body = new QWidget(accordion);
    auto* layout = new QVBoxLayout(body);
    layout->setContentsMargins(16, 6, 6, 10);
    body->hide();
    accordion->column->addWidget(header);
    accordion->column->addWidget(body);
    accordion->group->addButton(header);
    QObject::connect(header, &QToolButton::toggled, accordion, [accordion, header, body](bool open) {
        if (open && accordion->exclusive) {
            for (auto* other : accordion->group->buttons())
                if (other != header) other->setChecked(false);
        }
        header->setArrowType(open ? Qt::DownArrow : Qt::RightArrow);
        body->setVisible(open);
    });
    header->setChecked(expanded != 0);
    return body;
}

extern "C" void* qt_dialog(void* handle, const char* title, int width, int height) {
    auto* dialog = new QDialog(static_cast<QWidget*>(handle));
    dialog->setWindowTitle(QString::fromUtf8(title));
    dialog->resize(width, height);
    new QVBoxLayout(dialog);
    return dialog;
}

extern "C" int qt_dialog_exec(void* handle) {
    auto* dialog = static_cast<QDialog*>(handle);
    return !dialog->isVisible() && dialog->exec() == QDialog::Accepted;
}

extern "C" void qt_dialog_finish(void* handle, int accept) {
    auto* dialog = static_cast<QDialog*>(handle);
    if (accept) dialog->accept(); else dialog->reject();
}

extern "C" void* qt_wizard(void* handle, const char* title) {
    auto* wizard = new QWizard(static_cast<QWidget*>(handle));
    wizard->setWindowTitle(QString::fromUtf8(title));
    return wizard;
}

extern "C" void* qt_wizard_page(void* handle, const char* title, const char* subtitle, int validator) {
    auto* wizard = static_cast<QWizard*>(handle);
    auto* page = new ValidatedPage(validator);
    page->setTitle(QString::fromUtf8(title));
    page->setSubTitle(QString::fromUtf8(subtitle));
    new QVBoxLayout(page);
    wizard->addPage(page);
    return page;
}

extern "C" int qt_wizard_exec(void* handle) {
    auto* wizard = static_cast<QWizard*>(handle);
    return !wizard->isVisible() && wizard->exec() == QDialog::Accepted;
}

extern "C" int qt_run(void* (*setup)()) {
    int argc = 1;
    char app_name[] = "monograph_rust_qt";
    char* argv[] = {app_name, nullptr};
    QApplication app(argc, argv);
    monograph::EventBridge bridge;
    eventBridge = &bridge;
    app.setStyleSheet(R"(
        QWidget { background: #f5f7fb; color: #1e293b; font-family: "Segoe UI"; font-size: 14px; }
        QLabel#heading { font-size: 26px; font-weight: 600; color: #172554; }
        QLabel#muted { color: #52647d; }
        QLabel#value { font-size: 24px; font-weight: 600; color: #1d4ed8; }
        QLineEdit, QListWidget, QCalendarWidget { background: white; border: 1px solid #cbd5e1; border-radius: 6px; }
        QLineEdit { padding: 9px; }
        QListWidget::item { padding: 9px; }
        QListWidget::item:selected { background: #dbeafe; color: #1e3a8a; }
        QPushButton { background: #e2e8f0; border: 1px solid #cbd5e1; border-radius: 6px; padding: 8px 12px; }
        QPushButton:hover { background: #cbd5e1; }
        QPushButton:focus, QLineEdit:focus { border: 1px solid #2563eb; }
        QToolButton { background: #e2e8f0; border: 1px solid #cbd5e1; border-radius: 5px; padding: 8px; text-align: left; }
        QToolButton:checked { background: #dbeafe; }
    )");
    auto* window = static_cast<QWidget*>(setup());
    if (!window) {
        eventBridge = nullptr;
        return 1;
    }
    window->show();
    const int result = app.exec();
    delete window;
    eventBridge = nullptr;
    return result;
}
