#include <QApplication>
#include <QLabel>
#include <QPushButton>
#include <QVBoxLayout>
#include <QWidget>

// These functions expose a small subset of Qt Widgets to the Rust application.
extern "C" void* qt_window(const char* title, int width, int height) {
    auto* window = new QWidget;
    window->setWindowTitle(QString::fromUtf8(title));
    window->resize(width, height);
    new QVBoxLayout(window);
    return window;
}

extern "C" void* qt_label(void* handle, const char* text) {
    auto* window = static_cast<QWidget*>(handle);
    auto* label = new QLabel(QString::fromUtf8(text), window);
    window->layout()->addWidget(label);
    return label;
}

extern "C" void qt_button(void* handle, const char* text,
                          void (*clicked)(void*), void* context) {
    auto* window = static_cast<QWidget*>(handle);
    auto* button = new QPushButton(QString::fromUtf8(text), window);
    window->layout()->addWidget(button);
    QObject::connect(button, &QPushButton::clicked, window,
                     [clicked, context]() { clicked(context); });
}

extern "C" void qt_set_text(void* label, const char* text) {
    static_cast<QLabel*>(label)->setText(QString::fromUtf8(text));
}

extern "C" int qt_run(void* (*setup)()) {
    int argc = 1;
    char app_name[] = "monograph_rust_qt";
    char* argv[] = {app_name, nullptr};
    QApplication app(argc, argv);
    auto* window = static_cast<QWidget*>(setup());
    window->show();
    const int result = app.exec();
    delete window;
    return result;
}
