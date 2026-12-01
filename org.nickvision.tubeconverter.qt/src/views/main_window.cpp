#include "views/main_window.h"
#include <QAction>
#include <QApplication>
#include <QCloseEvent>
#include <QDialogButtonBox>
#include <QIcon>
#include <QKeySequence>
#include <QMenu>
#include <QMenuBar>
#include <QMessageBox>
#include <QMetaObject>
#include <QObject>
#include <QShortcut>
#include <QSizePolicy>
#include <QString>
#include <QToolBar>
#include <QWidget>
#include <Qt>
#include <array>
#include <oclero/qlementine/icons/Icons16.hpp>
#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/widgets/AboutDialog.hpp>
#include <oclero/qlementine/widgets/NavigationSidebar.hpp>
#include <oclero/qlementine/widgets/NavigationView.hpp>
#include <oclero/qlementine/widgets/UnifiedDialog.hpp>
#include <oclero/qlementine/widgets/UnifiedWindow.hpp>
#include <utility>
#include "app.h"
#include "application.h"
#include "configuration.h"
#include "helpers/translation_notifier.h"
#include "pages/downloads_page.h"
#include "pages/history_page.h"
#include "pages/home_page.h"
#include "pages/keyring_page.h"
#include "translation.h"
#include "ui_main_window.h"
#include "views/settings_dialog.h"

namespace parabolic::qt::views
{
    MainWindow::MainWindow(QWidget* parent)
        : UnifiedWindow{ parent },
          m_ui{ new Ui::MainWindow() }
    {
        m_ui->setupUi(this);
        m_ui->container->setWindowFlags(Qt::Widget);
        setCentralWidget(m_ui->container);
        setLeadingWidget(m_ui->navigation_view->sidebar());
        setContentCornerRadius(12);
        titleBar()->setContentWidget(m_ui->toolbar);
        m_ui->act_toggle_sidebar->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Navigation_UiPanelLeftCollapse)));
        m_ui->act_add_download->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Action_Download)));
        m_ui->act_add_credential->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Document_New)));
        m_ui->act_edit_credential->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_Pen)));
        m_ui->act_remove_credential->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Action_Trash)));
        m_ui->act_settings->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Navigation_Settings)));
        QWidget* spacer{ new QWidget(m_ui->toolbar) };
        spacer->setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Preferred);
        m_toolbar_spacer = m_ui->toolbar->insertWidget(m_ui->act_settings, spacer);
#ifdef __APPLE__
        QMenuBar* menu_bar{ new QMenuBar(nullptr) };
        QMenu* app_menu{ menu_bar->addMenu(QString()) };
        app_menu->addAction(m_ui->act_about);
        app_menu->addAction(m_ui->act_settings);
        m_ui->act_settings->setIconVisibleInMenu(false);
#else
        QMenuBar* menu_bar{ new QMenuBar(m_ui->toolbar) };
        m_ui->toolbar->insertWidget(m_ui->act_toggle_sidebar, menu_bar);
#endif
        m_file_menu = menu_bar->addMenu(QString());
        m_file_menu->addAction(m_ui->act_add_download);
#ifndef __APPLE__
        m_file_menu->addSeparator();
        m_file_menu->addAction(m_ui->act_quit);
#endif
        m_edit_menu = menu_bar->addMenu(QString());
#ifndef __APPLE__
        m_edit_menu->addAction(m_ui->act_settings);
#else
        m_edit_menu->addAction(m_ui->act_undo);
        m_edit_menu->addAction(m_ui->act_redo);
        m_edit_menu->addSeparator();
        m_edit_menu->addAction(m_ui->act_cut);
        m_edit_menu->addAction(m_ui->act_copy);
        m_edit_menu->addAction(m_ui->act_paste);
        m_edit_menu->addAction(m_ui->act_select_all);
        m_ui->act_undo->setShortcut(QKeySequence::Undo);
        m_ui->act_redo->setShortcut(QKeySequence::Redo);
        m_ui->act_cut->setShortcut(QKeySequence::Cut);
        m_ui->act_copy->setShortcut(QKeySequence::Copy);
        m_ui->act_paste->setShortcut(QKeySequence::Paste);
        m_ui->act_select_all->setShortcut(QKeySequence::SelectAll);
        for (const auto& [action, method] :
             std::array<std::pair<QAction*, const char*>, 6>{ { { m_ui->act_undo, "undo" },
                                                                { m_ui->act_redo, "redo" },
                                                                { m_ui->act_cut, "cut" },
                                                                { m_ui->act_copy, "copy" },
                                                                { m_ui->act_paste, "paste" },
                                                                { m_ui->act_select_all, "selectAll" } } })
        {
            connect(action,
                    &QAction::triggered,
                    this,
                    [method]
                    {
                        if (QWidget * focus{ QApplication::focusWidget() })
                        {
                            QMetaObject::invokeMethod(focus, method);
                        }
                    });
        }
        m_view_menu = menu_bar->addMenu(QString());
        m_view_menu->addAction(m_ui->act_toggle_sidebar);
#endif
        m_keyring_menu = menu_bar->addMenu(QString());
        m_keyring_menu->addAction(m_ui->act_add_credential);
        m_keyring_menu->addAction(m_ui->act_edit_credential);
        m_keyring_menu->addAction(m_ui->act_remove_credential);
#ifdef __APPLE__
        m_window_menu = menu_bar->addMenu(QString());
        m_window_menu->addAction(m_ui->act_minimize);
        m_window_menu->addAction(m_ui->act_zoom);
#endif
        m_help_menu = menu_bar->addMenu(QString());
        m_help_menu->addAction(m_ui->act_whats_new);
#ifndef __APPLE__
        m_help_menu->addAction(m_ui->act_about);
#endif
        pages::HomePage* home_page{ new pages::HomePage(m_ui->navigation_view) };
        m_ui->navigation_view->addPage(home_page,
                                       {},
                                       QIcon(oclero::qlementine::icons::iconPath(
                                               oclero::qlementine::icons::Icons16::Navigation_Home)));
        m_ui->navigation_view->addPage(new pages::KeyringPage(m_ui->act_add_credential,
                                                              m_ui->act_edit_credential,
                                                              m_ui->act_remove_credential,
                                                              m_ui->navigation_view),
                                       {},
                                       QIcon(oclero::qlementine::icons::iconPath(
                                               oclero::qlementine::icons::Icons16::Misc_Password)));
        m_ui->navigation_view->addPage(new pages::DownloadsPage(m_ui->navigation_view),
                                       {},
                                       QIcon(oclero::qlementine::icons::iconPath(
                                               oclero::qlementine::icons::Icons16::Action_Download)));
        m_ui->navigation_view->addBottomPage(new pages::HistoryPage(m_ui->navigation_view),
                                             {},
                                             QIcon(oclero::qlementine::icons::iconPath(
                                                     oclero::qlementine::icons::Icons16::Misc_Clock)));
        translate();
        connect(qobject_cast<App*>(QApplication::instance())->translation_notifier(),
                &helpers::TranslationNotifier::translation_changed,
                this,
                &MainWindow::translate);
        connect(new QShortcut(QKeySequence::Close, this), &QShortcut::activated, this, &QWidget::close);
        connect(home_page, &pages::HomePage::about_requested, this, &MainWindow::about);
        connect(home_page, &pages::HomePage::whats_new_requested, this, &MainWindow::whats_new);
        connect(m_ui->navigation_view,
                &oclero::qlementine::NavigationView::currentIndexChanged,
                this,
                &MainWindow::page_changed);
        connect(m_ui->act_about, &QAction::triggered, this, &MainWindow::about);
        connect(m_ui->act_add_download, &QAction::triggered, this, &MainWindow::add_download);
        connect(m_ui->act_minimize, &QAction::triggered, this, &QWidget::showMinimized);
        connect(m_ui->act_quit, &QAction::triggered, this, &QWidget::close);
        connect(m_ui->act_whats_new, &QAction::triggered, this, &MainWindow::whats_new);
        connect(m_ui->act_zoom,
                &QAction::triggered,
                this,
                [this]
                {
                    if (isMaximized())
                    {
                        showNormal();
                    }
                    else
                    {
                        showMaximized();
                    }
                });
        connect(m_ui->act_settings, &QAction::triggered, this, &MainWindow::settings);
        connect(m_ui->act_toggle_sidebar, &QAction::triggered, this, &MainWindow::toggle_sidebar);
        const configuration::Configuration& configuration{ application::State::instance().configuration() };
        resize(configuration.window_geometry().width(), configuration.window_geometry().height());
        move(configuration.window_geometry().x(), configuration.window_geometry().y());
        if (configuration.window_geometry().is_maximized())
        {
            setWindowState(windowState() | Qt::WindowMaximized);
        }
        if (configuration.collapse_sidebar())
        {
            m_ui->navigation_view->sidebar()->toggleCompact();
        }
        page_changed();
    }

    MainWindow::~MainWindow()
    {
        delete m_ui;
    }

    void MainWindow::closeEvent(QCloseEvent* event)
    {
        configuration::Configuration& configuration{ application::State::instance().configuration() };
        if (isMaximized())
        {
            configuration.set_window_geometry({ configuration.window_geometry().width(),
                                                configuration.window_geometry().height(),
                                                true,
                                                configuration.window_geometry().x(),
                                                configuration.window_geometry().y() });
        }
        else
        {
            configuration.set_window_geometry({ width(), height(), false, x(), y() });
        }
        event->accept();
    }

    void MainWindow::about()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        const application::Product& product{ application::State::instance().product() };
        oclero::qlementine::AboutDialog dialog{ this };
        dialog.setWindowTitle(translator._p("AppName", "About Paraboloc"));
        dialog.setIcon(QIcon(":/org.nickvision.tubeconverter.svg"));
        dialog.setApplicationName(QString::fromStdString(product.short_name()));
        dialog.setApplicationVersion(QString::fromStdString(product.version().to_string()));
        dialog.setDescription(QString::fromStdString(product.description()));
        dialog.setWebsiteUrl(QString::fromStdString(product.repo_url()));
        dialog.setLicense("MIT");
        dialog.setCopyright("© 2026 Nickvision");
        dialog.addSocialMediaLink(translator._("Issues"),
                                  QString::fromStdString(product.issues_url()),
                                  oclero::qlementine::appStyle()->makeThemedIcon(
                                          oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_Debug)));
        dialog.addSocialMediaLink(translator._("Discussions"),
                                  QString::fromStdString(product.discussions_url()),
                                  oclero::qlementine::appStyle()->makeThemedIcon(oclero::qlementine::icons::iconPath(
                                          oclero::qlementine::icons::Icons16::Misc_Comment)));
        dialog.exec();
    }

    void MainWindow::add_download() const
    {
        m_ui->navigation_view->setCurrentIndex(2);
    }

    void MainWindow::page_changed()
    {
        const bool on_keyring{ m_ui->navigation_view->currentIndex() == 1 };
        m_keyring_menu->menuAction()->setVisible(on_keyring);
        m_ui->act_add_credential->setEnabled(on_keyring);
        if (on_keyring)
        {
            m_ui->toolbar->insertAction(m_toolbar_spacer, m_ui->act_keyring_separator);
            m_ui->toolbar->insertAction(m_toolbar_spacer, m_ui->act_add_credential);
            m_ui->toolbar->insertAction(m_toolbar_spacer, m_ui->act_edit_credential);
            m_ui->toolbar->insertAction(m_toolbar_spacer, m_ui->act_remove_credential);
        }
        else
        {
            m_ui->toolbar->removeAction(m_ui->act_keyring_separator);
            m_ui->toolbar->removeAction(m_ui->act_add_credential);
            m_ui->toolbar->removeAction(m_ui->act_edit_credential);
            m_ui->toolbar->removeAction(m_ui->act_remove_credential);
            m_ui->act_edit_credential->setEnabled(false);
            m_ui->act_remove_credential->setEnabled(false);
        }
    }

    void MainWindow::settings()
    {
        SettingsDialog dialog{ this };
        dialog.exec();
    }

    void MainWindow::toggle_sidebar() const
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        bool is_collapsed{ m_ui->navigation_view->sidebar()->compact() };
        application::State::instance().configuration().set_collapse_sidebar(!is_collapsed);
        m_ui->navigation_view->sidebar()->toggleCompact();
        m_ui->act_toggle_sidebar->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(oclero::qlementine::icons::iconPath(
                is_collapsed ? oclero::qlementine::icons::Icons16::Navigation_UiPanelLeftExpand
                             : oclero::qlementine::icons::Icons16::Navigation_UiPanelLeftCollapse)));
        m_ui->act_toggle_sidebar->setToolTip(is_collapsed ? translator._("Expand Sidebar") : translator._("Collapse Sidebar"));
    }

    void MainWindow::translate()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        setWindowTitle(translator._p("AppName", "Parabolic"));
        m_ui->navigation_view->sidebar()->setItemText(0, translator._("Home"));
        m_ui->navigation_view->sidebar()->setItemText(1, translator._("Keyring"));
        m_ui->navigation_view->sidebar()->setItemText(2, translator._("Downloads"));
        m_ui->navigation_view->sidebar()->setItemText(3, translator._("History"));
        m_ui->act_toggle_sidebar->setText(translator._("Toggle Sidebar"));
        m_ui->act_toggle_sidebar->setToolTip(m_ui->navigation_view->sidebar()->compact() ? translator._("Expand Sidebar")
                                                                                         : translator._("Collapse Sidebar"));
        m_ui->act_about->setText(translator._p("AppName", "About Parabolic"));
        m_ui->act_add_download->setText(translator._("Add Download"));
        m_ui->act_add_download->setToolTip(QString::fromStdString(
                translator._("{} ({})",
                             translator._("Add Download"),
                             m_ui->act_add_download->shortcut().toString(QKeySequence::NativeText).toStdString())));
        m_ui->act_add_credential->setText(translator._("Add"));
        m_ui->act_add_credential->setToolTip(QString::fromStdString(
                translator._("{} ({})",
                             translator._("Add Credential"),
                             m_ui->act_add_credential->shortcut().toString(QKeySequence::NativeText).toStdString())));
        m_ui->act_edit_credential->setText(translator._("Edit"));
        m_ui->act_edit_credential->setToolTip(translator._("Edit Credential"));
        m_ui->act_remove_credential->setText(translator._("Remove"));
        m_ui->act_remove_credential->setToolTip(QString::fromStdString(
                translator._("{} ({})",
                             translator._("Remove Credential"),
                             m_ui->act_remove_credential->shortcut().toString(QKeySequence::NativeText).toStdString())));
        m_ui->act_minimize->setText(translator._("Minimize"));
        m_ui->act_quit->setText(translator._("Quit"));
        m_ui->act_whats_new->setText(translator._("What's New?"));
        m_ui->act_zoom->setText(translator._("Zoom"));
        m_ui->act_copy->setText(translator._("Copy"));
        m_ui->act_cut->setText(translator._("Cut"));
        m_ui->act_paste->setText(translator._("Paste"));
        m_ui->act_redo->setText(translator._("Redo"));
        m_ui->act_select_all->setText(translator._("Select All"));
        m_ui->act_undo->setText(translator._("Undo"));
        m_file_menu->setTitle(translator._("File"));
        m_edit_menu->setTitle(translator._("Edit"));
        m_keyring_menu->setTitle(translator._("Keyring"));
        m_help_menu->setTitle(translator._("Help"));
#ifdef __APPLE__
        m_view_menu->setTitle(translator._("View"));
        m_window_menu->setTitle(translator._("Window"));
#endif
        m_ui->act_settings->setText(translator._("Settings"));
        m_ui->act_settings->setToolTip(QString::fromStdString(
                translator._("{} ({})",
                             translator._("Settings"),
                             m_ui->act_settings->shortcut().toString(QKeySequence::NativeText).toStdString())));
    }

    void MainWindow::whats_new()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        oclero::qlementine::UnifiedDialog::messageBox(this,
                                                      QMessageBox::Information,
                                                      translator._("What's New?"),
                                                      translator._("What's New?"),
                                                      QString::fromStdString(
                                                              application::State::instance().product().changelog()),
                                                      QDialogButtonBox::Ok,
                                                      QDialogButtonBox::NoButton,
                                                      Qt::MarkdownText);
    }
}
