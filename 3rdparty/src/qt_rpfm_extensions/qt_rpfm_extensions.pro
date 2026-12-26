#-------------------------------------------------
#
# Project created by QtCreator 2018-09-28T23:28:57
#
#-------------------------------------------------

QT       += widgets uitools

!contains(DEFINES, RPFM_NO_KDE) {
    # KF6 frameworks (no longer have qmake integration, use include/lib paths directly).
    # We add each KF6 module subdir so transitive includes (e.g. KTextEditor -> KParts -> KCoreAddons) resolve.
    KF6_MODULES = BreezeIcons KIconThemes KTextEditor KWidgetsAddons KCompletion KXmlGui \
                  KParts KCoreAddons KSyntaxHighlighting KConfig KConfigCore KConfigGui \
                  KConfigWidgets KColorScheme KCodecs KI18n
    windows {
        for(mod, KF6_MODULES): INCLUDEPATH += C:/CraftRoot/include/KF6/$$mod
    } else {
        for(mod, KF6_MODULES): INCLUDEPATH += /usr/include/KF6/$$mod
    }
    LIBS += -lKF6BreezeIcons -lKF6Completion -lKF6IconThemes -lKF6TextEditor -lKF6XmlGui -lKF6WidgetsAddons
}

TARGET = qt_rpfm_extensions
TEMPLATE = lib

# We only want the release version, as this lib is not going to get "advanced" stuff.
# In case you want to build the debug version, change the following line, removing the "release".
CONFIG += staticlib release

DEFINES += QT_RPFM_EXTENSIONS_LIBRARY

# The following define makes your compiler emit warnings if you use
# any feature of Qt which has been marked as deprecated (the exact warnings
# depend on your compiler). Please consult the documentation of the
# deprecated API in order to know how to port your code away from it.
DEFINES += QT_DEPRECATED_WARNINGS

# You can also make your code fail to compile if you use deprecated APIs.
# In order to do so, uncomment the following line.
# You can also select to disable deprecated APIs only up to a certain version of Qt.
DEFINES += QT_DISABLE_DEPRECATED_BEFORE=0x060000    # disables all the APIs deprecated before Qt 6.0.0

SOURCES += \
    src/colour_item_delegate.cpp \
    src/extended_q_styled_item_delegate.cpp \
    src/group_formation_canvas.cpp \
    src/kcolor_combo.cpp \
    src/kline_edit_custom.cpp \
    src/kmessage_widget.cpp \
    src/kshortcuts_dialog.cpp \
    src/q_main_window_custom.cpp \
    src/packed_file_model.cpp \
    src/qstring_item_delegate.cpp \
    src/search_match_item_delegate.cpp \
    src/combobox_item_delegate.cpp \
    src/qt_long_long_spinbox.cpp \
    src/resizable_label.cpp \
    src/responsive_widget.cpp \
    src/spinbox_item_delegate.cpp \
    src/doublespinbox_item_delegate.cpp \
    src/eliding_check_box.cpp \
    src/filter_header_view.cpp \
    src/flow_layout.cpp \
    src/spoiler.cpp \
    src/tableview_command_palette.cpp \
    src/tableview_filter.cpp \
    src/tableview_frozen.cpp \
    src/text_editor.cpp \
    src/tips_item_delegate.cpp \
    src/tree_item_delegate.cpp \
    src/treeview_draggable.cpp \
    src/unit_variant_item_delegate.cpp \
    src/treeview_filter.cpp \
    src/ui_loader.cpp \
    src/command_palette.cpp \
    src/q_dialog_custom.cpp

INCLUDEPATH += include

HEADERS += \
    include/command_palette.h \
    include/colour_item_delegate.h \
    include/extended_q_styled_item_delegate.h \
    include/group_formation_canvas.h \
    include/kline_edit_custom.h \
    include/kmessage_widget.h \
    include/kshortcuts_dialog.h \
    include/qt_long_long_spinbox.h \
    include/qt_subclasses_global.h \
    include/tableview_command_palette.h \
    include/tableview_filter.h \
    include/tableview_frozen.h \
    include/combobox_item_delegate.h \
    include/spinbox_item_delegate.h \
    include/doublespinbox_item_delegate.h \
    include/eliding_check_box.h \
    include/filter_header_view.h \
    include/flow_layout.h \
    include/text_editor.h \
    include/tips_item_delegate.h \
    include/tree_item_delegate.h \
    include/treeview_draggable.h \
    include/treeview_filter.h \
    include/ui_loader.h \
    include/qstring_item_delegate.h \
    include/search_match_item_delegate.h \
    include/packed_file_model.h \
    include/resizable_label.h \
    include/responsive_widget.h \
    include/q_main_window_custom.h \
    include/spoiler.h \
    include/kcolor_combo.h \
    include/unit_variant_item_delegate.h \
    include/q_dialog_custom.h

release:DESTDIR = release
release:OBJECTS_DIR = release/.obj
release:MOC_DIR = release/.moc
release:RCC_DIR = release/.rcc
release:UI_DIR = release/.ui

debug:DESTDIR = debug
debug:OBJECTS_DIR = debug/.obj
debug:MOC_DIR = debug/.moc
debug:RCC_DIR = debug/.rcc
debug:UI_DIR = debug/.ui

windows {
    INCLUDEPATH += C:/CraftRoot/include

    !contains(DEFINES, RPFM_NO_KDE) {
        # Fix for the broken KSyntaxHighlighting include on linux, by AaronBPaden.
        INCLUDEPATH += C:/CraftRoot/include/KF6/KSyntaxHighlighting

        # Same fix for the build machine.
        INCLUDEPATH += D:/Craft/include/KF6/KSyntaxHighlighting
    }
}

unix {

    # Make sure clang is used for compilation. Otherwise RPFM will fail to link.
    QMAKE_CC = clang

    !macx {
        # For some reason, these flags fuck up compilation on windows, so we leave them linux only.
        QMAKE_CXXFLAGS = -Wl,-rpath='${ORIGIN}'
    }

    !contains(DEFINES, RPFM_NO_KDE) {
        # Fix for the broken KSyntaxHighlighting include on linux, by AaronBPaden.
        INCLUDEPATH += /usr/include/KF6/KSyntaxHighlighting
    }
}

# This means we generate all the artifacts in target and drop the final lib in libs.
DESTDIR         = ../../builds
BASEDIR         = ../../../target/qt_rpfm_extensions
MOC_DIR         = ../../../target/qt_rpfm_extensions/moc
OBJECTS_DIR     = ../../../target/qt_rpfm_extensions/obj

# Fix for make failing due to missing folders.
commands = ; $(MKDIR -p) BASEDIR; $(MKDIR -p) $MOC_DIR; $(MKDIR -p) $OBJECTS_DIR
