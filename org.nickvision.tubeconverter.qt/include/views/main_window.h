#ifndef MAINWINDOW_H
#define MAINWINDOW_H

#include <QAction>
#include <QCloseEvent>
#include <QMenu>
#include <QShortcut>
#include <QWidget>
#include <oclero/qlementine/widgets/UnifiedWindow.hpp>

namespace Ui
{
    class MainWindow;
}

namespace parabolic::qt::views
{
    class MainWindow : public oclero::qlementine::UnifiedWindow
    {
        Q_OBJECT

    public:
        MainWindow(QWidget* parent = nullptr);
        ~MainWindow() override;
        MainWindow(const MainWindow&) = delete;
        MainWindow(MainWindow&&) = delete;
        MainWindow& operator=(const MainWindow&) = delete;
        MainWindow& operator=(MainWindow&&) = delete;

    protected:
        void closeEvent(QCloseEvent* event) override;

    private:
        Q_SLOT void about();
        Q_SLOT void add_credential() const;
        Q_SLOT void add_download() const;
        Q_SLOT void invoke_method_on_focus(const char* method);
        Q_SLOT void page_changed();
        Q_SLOT void settings();
        Q_SLOT void toggle_sidebar() const;
        Q_SLOT void translate();
        Q_SLOT void whats_new();
        QAction* m_toolbar_spacer{ nullptr };
        QShortcut* m_secondary_add_shortcut{ nullptr };
        QShortcut* m_secondary_remove_shortcut{ nullptr };
        QMenu* m_file_menu{ nullptr };
        QMenu* m_edit_menu{ nullptr };
        QMenu* m_view_menu{ nullptr };
        QMenu* m_keyring_menu{ nullptr };
        QMenu* m_window_menu{ nullptr };
        QMenu* m_help_menu{ nullptr };
        Ui::MainWindow* m_ui{ nullptr };
    };
}

#endif
