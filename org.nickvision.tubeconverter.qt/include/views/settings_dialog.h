#ifndef SETTINGSDIALOG_H
#define SETTINGSDIALOG_H

#include <QWidget>
#include <oclero/qlementine/widgets/Sheet.hpp>
#include <string>
#include <vector>
#include "postprocessing.h"

namespace Ui
{
    class SettingsDialog;
}

namespace parabolic::qt::views
{
    class SettingsDialog : public oclero::qlementine::Sheet
    {
        Q_OBJECT

    public:
        SettingsDialog(QWidget* parent = nullptr);
        ~SettingsDialog() override;
        SettingsDialog(const SettingsDialog&) = delete;
        SettingsDialog(SettingsDialog&&) = delete;
        SettingsDialog& operator=(const SettingsDialog&) = delete;
        SettingsDialog& operator=(SettingsDialog&&) = delete;

    private:
        Q_SLOT void add_argument();
        Q_SLOT void argument_selection_changed();
        Q_SLOT void browse_cookies_file();
        Q_SLOT void change_language();
        Q_SLOT void change_theme();
        Q_SLOT void edit_argument();
        Q_SLOT void learn_more();
        Q_SLOT void remove_argument();
        Q_SLOT void save();
        Q_SLOT void translate();
        std::vector<std::string> m_languages;
        std::vector<postprocessing::Argument> m_arguments;
        Ui::SettingsDialog* m_ui{ nullptr };
    };
}

#endif
