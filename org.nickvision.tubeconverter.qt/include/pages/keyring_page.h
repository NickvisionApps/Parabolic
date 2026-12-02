#ifndef KEYRINGPAGE_H
#define KEYRINGPAGE_H

#include <QAction>
#include <QShowEvent>
#include <QWidget>
#include <vector>
#include "keyring.h"

namespace Ui
{
    class KeyringPage;
}

namespace parabolic::qt::pages
{
    class KeyringPage : public QWidget
    {
        Q_OBJECT

    public:
        KeyringPage(QAction* add_credential, QAction* edit_credential, QAction* remove_credential, QWidget* parent = nullptr);
        ~KeyringPage() override;
        KeyringPage(const KeyringPage&) = delete;
        KeyringPage(KeyringPage&&) = delete;
        KeyringPage& operator=(const KeyringPage&) = delete;
        KeyringPage& operator=(KeyringPage&&) = delete;

    protected:
        void showEvent(QShowEvent* event) override;

    private:
        Q_SLOT void add_credential();
        Q_SLOT void credential_selection_changed();
        Q_SLOT void edit_credential();
        Q_SLOT void reload();
        Q_SLOT void remove_credential();
        Q_SLOT void search();
        Q_SLOT void translate();
        QAction* m_add_credential{ nullptr };
        QAction* m_edit_credential{ nullptr };
        QAction* m_remove_credential{ nullptr };
        std::vector<keyring::Credential> m_credentials;
        Ui::KeyringPage* m_ui{ nullptr };
    };
}

#endif
