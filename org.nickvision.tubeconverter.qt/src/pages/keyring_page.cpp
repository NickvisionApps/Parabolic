#include "pages/keyring_page.h"
#include <QAction>
#include <QApplication>
#include <QDialog>
#include <QMessageBox>
#include <QObject>
#include <QPalette>
#include <QShowEvent>
#include <QStackedWidget>
#include <QString>
#include <QTableWidget>
#include <QTableWidgetItem>
#include <QToolButton>
#include <QWidget>
#include <cstddef>
#include <expected>
#include <oclero/qlementine/icons/Icons16.hpp>
#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <string>
#include <vector>
#include "app.h"
#include "application.h"
#include "controls/empty_state.h"
#include "controls/keyring_credential_dialog.h"
#include "helpers/translation_notifier.h"
#include "keyring.h"
#include "translation.h"
#include "ui_keyring_page.h"

namespace parabolic::qt::pages
{
    KeyringPage::KeyringPage(QAction* add_credential, QAction* edit_credential, QAction* remove_credential, QWidget* parent)
        : QWidget{ parent },
          m_add_credential{ add_credential },
          m_edit_credential{ edit_credential },
          m_remove_credential{ remove_credential },
          m_ui{ new Ui::KeyringPage() }
    {
        m_ui->setupUi(this);
        setBackgroundRole(QPalette::Base);
        m_ui->empty_state->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_Password)));
        m_ui->btn_empty_add->setDefaultAction(m_add_credential);
        m_ui->tbl_credentials->addAction(m_add_credential);
        m_ui->tbl_credentials->addAction(m_edit_credential);
        m_ui->tbl_credentials->addAction(m_remove_credential);
        translate();
        connect(qobject_cast<App*>(QApplication::instance())->translation_notifier(),
                &helpers::TranslationNotifier::translation_changed,
                this,
                &KeyringPage::translate);
        connect(m_add_credential, &QAction::triggered, this, &KeyringPage::add_credential);
        connect(m_edit_credential, &QAction::triggered, this, &KeyringPage::edit_credential);
        connect(m_remove_credential, &QAction::triggered, this, &KeyringPage::remove_credential);
        connect(m_ui->tbl_credentials, &QTableWidget::itemDoubleClicked, this, &KeyringPage::edit_credential);
        connect(m_ui->tbl_credentials, &QTableWidget::itemSelectionChanged, this, &KeyringPage::credential_selection_changed);
    }

    KeyringPage::~KeyringPage()
    {
        delete m_ui;
    }

    void KeyringPage::showEvent(QShowEvent* event)
    {
        QWidget::showEvent(event);
        reload();
    }

    void KeyringPage::add_credential()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        std::vector<std::string> names;
        names.reserve(m_credentials.size());
        for (const keyring::Credential& credential : m_credentials)
        {
            names.push_back(credential.name());
        }
        controls::KeyringCredentialDialog dialog{ {}, names, this };
        if (dialog.exec() != QDialog::Accepted)
        {
            return;
        }
        std::expected<void, std::string> result{ application::State::instance().keyring().add(dialog.credential()) };
        if (!result)
        {
            QMessageBox::critical(this,
                                  translator._("Error"),
                                  QString::fromStdString(translator._("System keyring error: {}", result.error())));
            return;
        }
        reload();
    }

    void KeyringPage::credential_selection_changed()
    {
        m_edit_credential->setEnabled(m_ui->tbl_credentials->currentRow() >= 0);
        m_remove_credential->setEnabled(m_ui->tbl_credentials->currentRow() >= 0);
    }

    void KeyringPage::edit_credential()
    {
        int row{ m_ui->tbl_credentials->currentRow() };
        if (row < 0)
        {
            return;
        }
        const translation::Translator& translator{ application::State::instance().translator() };
        std::expected<keyring::Credential, std::string> credential{ application::State::instance().keyring().get(
                m_credentials[static_cast<std::size_t>(row)].name()) };
        if (!credential)
        {
            QMessageBox::critical(this,
                                  translator._("Error"),
                                  QString::fromStdString(translator._("System keyring error: {}", credential.error())));
            return;
        }
        controls::KeyringCredentialDialog dialog{ *credential, {}, this };
        if (dialog.exec() != QDialog::Accepted)
        {
            return;
        }
        std::expected<void, std::string> result{ application::State::instance().keyring().update(dialog.credential()) };
        if (!result)
        {
            QMessageBox::critical(this,
                                  translator._("Error"),
                                  QString::fromStdString(translator._("System keyring error: {}", result.error())));
            return;
        }
        reload();
    }

    void KeyringPage::reload()
    {
        m_credentials = application::State::instance().keyring().get_all();
        m_ui->tbl_credentials->setRowCount(static_cast<int>(m_credentials.size()));
        for (std::size_t i{ 0 }; i < m_credentials.size(); i++)
        {
            m_ui->tbl_credentials->setItem(static_cast<int>(i),
                                           0,
                                           new QTableWidgetItem(QString::fromStdString(m_credentials[i].name())));
            m_ui->tbl_credentials->setItem(static_cast<int>(i),
                                           1,
                                           new QTableWidgetItem(QString::fromStdString(m_credentials[i].url())));
            m_ui->tbl_credentials->setItem(static_cast<int>(i),
                                           2,
                                           new QTableWidgetItem(QString::fromStdString(m_credentials[i].username())));
        }
        m_ui->stk_content->setCurrentIndex(m_credentials.empty() ? 0 : 1);
        credential_selection_changed();
    }

    void KeyringPage::remove_credential()
    {
        int row{ m_ui->tbl_credentials->currentRow() };
        if (row < 0)
        {
            return;
        }
        const translation::Translator& translator{ application::State::instance().translator() };
        const keyring::Credential& credential{ m_credentials[static_cast<std::size_t>(row)] };
        if (QMessageBox::question(this,
                                  translator._("Remove Credential"),
                                  QString::fromStdString(translator._("Are you sure you want to remove \"{}\"?",
                                                                      credential.name()))) != QMessageBox::Yes)
        {
            return;
        }
        std::expected<void, std::string> result{ application::State::instance().keyring().remove(credential.name()) };
        if (!result)
        {
            QMessageBox::critical(this,
                                  translator._("Error"),
                                  QString::fromStdString(translator._("System keyring error: {}", result.error())));
            return;
        }
        reload();
    }

    void KeyringPage::translate()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        m_ui->lbl_title->setText(translator._("Credentials"));
        m_ui->empty_state->setTitle(translator._("No Credentials"));
        m_ui->empty_state->setDescription(
                translator._("Add, delete, and modify credentials for validating websites. These will show in the add download "
                             "dialog for selection."));
        m_ui->tbl_credentials->setHorizontalHeaderLabels(
                { translator._("Name"), translator._("URL"), translator._("Username") });
    }
}
