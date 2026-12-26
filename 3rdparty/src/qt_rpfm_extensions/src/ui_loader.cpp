#include "ui_loader.h"

#ifdef RPFM_NO_KDE
#include "kmessage_widget.h"
#include <QComboBox>
#include <QGroupBox>
#include <QLineEdit>
#include <QTextEdit>
#endif

extern "C" QUiLoader* new_ui_loader(QObject* parent) {
    return new UiLoader(parent);
}

UiLoader::UiLoader(QObject* parent) : QUiLoader(parent) {}

QWidget* UiLoader::createWidget(const QString& className, QWidget* parent, const QString& name) {
#ifdef RPFM_NO_KDE
    QWidget* widget = nullptr;
    if (className == QLatin1String("KLineEdit")) {
        widget = new QLineEdit(parent);
    } else if (className == QLatin1String("KComboBox") || className == QLatin1String("KColorCombo")) {
        widget = new QComboBox(parent);
    } else if (className == QLatin1String("KTextEdit")) {
        widget = new QTextEdit(parent);
    } else if (className == QLatin1String("KMessageWidget")) {
        widget = kmessage_widget_new(parent);
    } else if (className == QLatin1String("KCollapsibleGroupBox")) {
        widget = new QGroupBox(parent);
    }

    if (widget != nullptr) {
        widget->setObjectName(name);
        return widget;
    }
#endif

    return QUiLoader::createWidget(className, parent, name);
}
