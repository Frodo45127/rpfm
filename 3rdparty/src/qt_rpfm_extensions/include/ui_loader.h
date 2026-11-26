#ifndef UI_LOADER_H
#define UI_LOADER_H

#include "qt_subclasses_global.h"
#include <QUiLoader>

extern "C" QUiLoader* new_ui_loader(QObject* parent = nullptr);

// Loader for the .ui templates. Without KDE, it creates plain Qt widgets in place of the KDE ones
// the templates use, so they load without designer plugins and without falling back to base classes.
class UiLoader : public QUiLoader {

public:
    explicit UiLoader(QObject* parent = nullptr);
    QWidget* createWidget(const QString& className, QWidget* parent = nullptr, const QString& name = QString()) override;
};

#endif // UI_LOADER_H
