#include "pages/keyring_page.h"
#include <QAction>
#include <QApplication>
#include <QCollator>
#include <QDateTime>
#include <QDialog>
#include <QFont>
#include <QHeaderView>
#include <QIcon>
#include <QLineEdit>
#include <QLocale>
#include <QObject>
#include <QPalette>
#include <QShowEvent>
#include <QStackedWidget>
#include <QString>
#include <QTableWidget>
#include <QTableWidgetItem>
#include <QToolButton>
#include <QWidget>
#include <Qt>
#include <algorithm>
#include <chrono>
#include <cstddef>
#include <expected>
#include <oclero/qlementine/icons/Icons16.hpp>
#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/widgets/EmptyState.hpp>
#include <oclero/qlementine/widgets/Sheet.hpp>
#include <string>
#include <utility>
#include <vector>
#include "app.h"
#include "application.h"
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
        m_ui->btn_add->setDefaultAction(m_add_credential);
        m_ui->btn_edit->setDefaultAction(m_edit_credential);
        m_ui->btn_remove->setDefaultAction(m_remove_credential);
        m_ui->txt_search->addAction(oclero::qlementine::appStyle()->makeThemedIcon(oclero::qlementine::icons::iconPath(
                                            oclero::qlementine::icons::Icons16::Navigation_Search)),
                                    QLineEdit::LeadingPosition);
        m_ui->empty_search->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Navigation_Search)));
        m_ui->tbl_credentials->horizontalHeader()->setDefaultAlignment(Qt::AlignLeft | Qt::AlignVCenter);
        m_ui->tbl_credentials->horizontalHeader()->setSectionResizeMode(QHeaderView::Stretch);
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
        connect(m_ui->txt_search, &QLineEdit::textChanged, this, &KeyringPage::search);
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
            oclero::qlementine::Sheet::showMessage(this,
                                                   translator._("Error"),
                                                   QString::fromStdString(
                                                           translator._("System keyring error: {}", result.error())),
                                                   {},
                                                   translator._("OK"));
            return;
        }
        reload();
    }

    void KeyringPage::credential_selection_changed()
    {
        int row{ m_ui->tbl_credentials->currentRow() };
        m_edit_credential->setEnabled(row >= 0);
        m_remove_credential->setEnabled(row >= 0);
        m_ui->stk_details->setCurrentIndex(row >= 0 ? 1 : 0);
        m_ui->icon_details->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                row >= 0 && !m_credentials[static_cast<std::size_t>(row)].icon().empty()
                        ? QString::fromStdString(m_credentials[static_cast<std::size_t>(row)].icon())
                        : QString(oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_Password))));
        if (row < 0)
        {
            return;
        }
        const translation::Translator& translator{ application::State::instance().translator() };
        const keyring::Credential& credential{ m_credentials[static_cast<std::size_t>(row)] };
        m_ui->lbl_details_name->setText(QString::fromStdString(credential.name()));
        for (const auto& [label, time] : { std::pair{ m_ui->lbl_details_created, &credential.created_on() },
                                           std::pair{ m_ui->lbl_details_modified, &credential.modified_on() } })
        {
            label->setText(QLocale().toString(QDateTime::fromStdTimePoint(
                                                      std::chrono::time_point_cast<std::chrono::milliseconds>(*time))
                                                      .toLocalTime(),
                                              QLocale::ShortFormat));
        }
        for (const auto& [label, value] : { std::pair{ m_ui->lbl_details_url, &credential.url() },
                                            std::pair{ m_ui->lbl_details_username, &credential.username() },
                                            std::pair{ m_ui->lbl_details_note, &credential.note() } })
        {
            label->setText(QString::fromStdString(value->empty() ? translator._("(None)") : *value));
            QFont font{ label->font() };
            font.setItalic(value->empty());
            label->setFont(font);
        }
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
            oclero::qlementine::Sheet::showMessage(this,
                                                   translator._("Error"),
                                                   QString::fromStdString(
                                                           translator._("System keyring error: {}", credential.error())),
                                                   {},
                                                   translator._("OK"));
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
            oclero::qlementine::Sheet::showMessage(this,
                                                   translator._("Error"),
                                                   QString::fromStdString(
                                                           translator._("System keyring error: {}", result.error())),
                                                   {},
                                                   translator._("OK"));
            return;
        }
        reload();
    }

    void KeyringPage::reload()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        m_credentials = application::State::instance().keyring().get_all();
        QCollator collator;
        collator.setCaseSensitivity(Qt::CaseInsensitive);
        std::ranges::sort(m_credentials,
                          collator,
                          [](const keyring::Credential& credential)
                          {
                              return QString::fromStdString(credential.name());
                          });
        m_ui->tbl_credentials->setRowCount(static_cast<int>(m_credentials.size()));
        for (std::size_t i{ 0 }; i < m_credentials.size(); i++)
        {
            m_ui->tbl_credentials
                    ->setItem(static_cast<int>(i),
                              0,
                              new QTableWidgetItem(oclero::qlementine::appStyle()->makeThemedIcon(
                                                           m_credentials[i].icon().empty()
                                                                   ? QString(oclero::qlementine::icons::iconPath(
                                                                             oclero::qlementine::icons::Icons16::Misc_Password))
                                                                   : QString::fromStdString(m_credentials[i].icon())),
                                                   QString::fromStdString(m_credentials[i].name())));
            for (int column{ 1 }; column < 3; column++)
            {
                const std::string& value{ column == 1 ? m_credentials[i].url() : m_credentials[i].username() };
                QTableWidgetItem* item{ new QTableWidgetItem(
                        QString::fromStdString(value.empty() ? translator._("(None)") : value)) };
                QFont font{ item->font() };
                font.setItalic(value.empty());
                item->setFont(font);
                m_ui->tbl_credentials->setItem(static_cast<int>(i), column, item);
            }
        }
        m_ui->stk_content->setCurrentIndex(m_credentials.empty() ? 0 : 1);
        search();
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
        if (oclero::qlementine::Sheet::showMessage(this,
                                                   translator._("Remove Credential"),
                                                   QString::fromStdString(
                                                           translator._("Are you sure you want to remove \"{}\"?",
                                                                        credential.name())),
                                                   translator._("Remove"),
                                                   translator._("Cancel")) != oclero::qlementine::Sheet::Result::Primary)
        {
            return;
        }
        std::expected<void, std::string> result{ application::State::instance().keyring().remove(credential.name()) };
        if (!result)
        {
            oclero::qlementine::Sheet::showMessage(this,
                                                   translator._("Error"),
                                                   QString::fromStdString(
                                                           translator._("System keyring error: {}", result.error())),
                                                   {},
                                                   translator._("OK"));
            return;
        }
        reload();
    }

    void KeyringPage::search()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        QString query{ m_ui->txt_search->text() };
        std::size_t results{ 0 };
        for (std::size_t i{ 0 }; i < m_credentials.size(); i++)
        {
            bool matches{ QString::fromStdString(m_credentials[i].name()).contains(query, Qt::CaseInsensitive) ||
                          QString::fromStdString(m_credentials[i].url()).contains(query, Qt::CaseInsensitive) ||
                          QString::fromStdString(m_credentials[i].username()).contains(query, Qt::CaseInsensitive) };
            m_ui->tbl_credentials->setRowHidden(static_cast<int>(i), !matches);
            results += matches ? 1 : 0;
        }
        int row{ m_ui->tbl_credentials->currentRow() };
        if (row >= 0 && m_ui->tbl_credentials->isRowHidden(row))
        {
            m_ui->tbl_credentials->clearSelection();
            m_ui->tbl_credentials->setCurrentItem(nullptr);
        }
        m_ui->stk_results->setCurrentIndex(results > 0 ? 0 : 1);
        m_ui->details->setVisible(results > 0);
        m_ui->lbl_count->setText(
                QString::fromStdString(query.isEmpty() ? translator._n("{} credential",
                                                                       "{} credentials",
                                                                       static_cast<unsigned long>(m_credentials.size()),
                                                                       m_credentials.size())
                                                       : translator._n("{} of {} credential",
                                                                       "{} of {} credentials",
                                                                       static_cast<unsigned long>(m_credentials.size()),
                                                                       results,
                                                                       m_credentials.size())));
        credential_selection_changed();
    }

    void KeyringPage::translate()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        m_ui->txt_search->setPlaceholderText(translator._("Search..."));
        m_ui->empty_search->setTitle(translator._("No Credentials Found"));
        m_ui->lbl_details_none_title->setText(translator._("No Credential Selected"));
        m_ui->lbl_details_none_description->setText(translator._("Select a credential to view its details."));
        m_ui->lbl_details_url_title->setText(QString::fromStdString(translator._("{}:", translator._("URL"))));
        m_ui->lbl_details_username_title->setText(QString::fromStdString(translator._("{}:", translator._("Username"))));
        m_ui->lbl_details_created_title->setText(translator._("Created On:"));
        m_ui->lbl_details_modified_title->setText(translator._("Last Modified On:"));
        m_ui->lbl_details_note_title->setText(QString::fromStdString(translator._("{}:", translator._("Note"))));
        m_ui->empty_state->setTitle(translator._("No Credentials"));
        m_ui->empty_state->setDescription(
                translator._("Add, delete, and modify credentials for validating websites. These will show in the add download "
                             "dialog for selection."));
        m_ui->tbl_credentials->setHorizontalHeaderLabels(
                { translator._("Name"), translator._("URL"), translator._("Username") });
    }
}
