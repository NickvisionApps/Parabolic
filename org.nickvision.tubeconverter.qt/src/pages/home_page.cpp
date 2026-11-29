#include "pages/home_page.h"
#include <QApplication>
#include <QCommandLinkButton>
#include <QIcon>
#include <QMessageBox>
#include <QObject>
#include <QPaintEvent>
#include <QPainter>
#include <QPainterPath>
#include <QPalette>
#include <QPen>
#include <QPoint>
#include <QPointF>
#include <QPushButton>
#include <QRectF>
#include <QShowEvent>
#include <QSize>
#include <QSizeF>
#include <QString>
#include <QToolButton>
#include <QWidget>
#include <Qt>
#include <oclero/qlementine/icons/Icons16.hpp>
#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/style/Theme.hpp>
#include "app.h"
#include "application.h"
#include "helpers/translation_notifier.h"
#include "translation.h"
#include "ui_home_page.h"

namespace parabolic::qt::pages
{
    HomePage::HomePage(QWidget* parent)
        : QWidget{ parent },
          m_ui{ new Ui::HomePage() }
    {
        m_ui->setupUi(this);
        setBackgroundRole(QPalette::Base);
        m_ui->lbl_icon->setPixmap(QIcon(":/org.nickvision.tubeconverter.svg").pixmap(QSize(64, 64), devicePixelRatioF()));
        m_ui->btn_add_download->setIcon(
                oclero::qlementine::appStyle()->makeThemedIcon(oclero::qlementine::icons::iconPath(
                                                                       oclero::qlementine::icons::Icons16::Document_New),
                                                               oclero::qlementine::appStyle()->theme().iconSizeMedium));
        m_ui->btn_tag_music_library->setIcon(
                oclero::qlementine::appStyle()->makeThemedIcon(oclero::qlementine::icons::iconPath(
                                                                       oclero::qlementine::icons::Icons16::Misc_Library),
                                                               oclero::qlementine::appStyle()->theme().iconSizeMedium));
        m_ui->ico_tip->setIconSize(QSize(20, 20));
        m_ui->ico_tip->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_LightBulbOn)));
        m_ui->btn_about->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_Info)));
        m_ui->btn_whats_new->setIcon(oclero::qlementine::appStyle()->makeThemedIcon(
                oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Misc_Stars)));
        m_ui->btn_keyring->setIcon(
                oclero::qlementine::appStyle()->makeThemedIcon(oclero::qlementine::icons::iconPath(
                                                                       oclero::qlementine::icons::Icons16::Misc_Password),
                                                               oclero::qlementine::appStyle()->theme().iconSizeMedium));
        translate();
        connect(qobject_cast<App*>(QApplication::instance())->translation_notifier(),
                &helpers::TranslationNotifier::translation_changed,
                this,
                &HomePage::translate);
        connect(m_ui->btn_about, &QToolButton::clicked, this, &HomePage::about_requested);
        connect(m_ui->btn_add_download, &QCommandLinkButton::clicked, this, &HomePage::add_download_requested);
        connect(m_ui->btn_tag_music_library, &QCommandLinkButton::clicked, this, &HomePage::tag_music_library_requested);
        connect(m_ui->btn_keyring, &QCommandLinkButton::clicked, this, &HomePage::keyring_requested);
        connect(m_ui->btn_whats_new, &QPushButton::clicked, this, &HomePage::whats_new);
    }

    HomePage::~HomePage()
    {
        delete m_ui;
    }

    void HomePage::paintEvent(QPaintEvent* /*event*/)
    {
        const oclero::qlementine::Theme& theme{ oclero::qlementine::appStyle()->theme() };
        QRectF bounds{ QRectF{ QPointF{ m_ui->card_tip->mapTo(this, QPoint{ 0, 0 }) }, QSizeF{ m_ui->card_tip->size() } }
                               .adjusted(0.5, 0.5, -0.5, -0.5) };
        QPainterPath card;
        card.addRoundedRect(bounds, 10, 10);
        QPainter painter{ this };
        painter.setRenderHint(QPainter::Antialiasing);
        painter.fillPath(card, theme.backgroundColorMain2);
        painter.setPen(QPen{ theme.borderColor, 1.0 });
        painter.drawPath(card);
        painter.setClipPath(card);
        painter.fillRect(QRectF{ bounds.left(), bounds.top(), 4.0, bounds.height() }, theme.primaryColor);
    }

    void HomePage::showEvent(QShowEvent* event)
    {
        QWidget::showEvent(event);
        m_ui->lbl_tip->setText(QString::fromStdString(application::State::instance().tip()));
    }

    void HomePage::translate()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        m_ui->lbl_greeting->setText(QString::fromStdString(application::State::instance().greeting()));
        m_ui->lbl_subtitle->setText(translator._("What would you like to do today?"));
        m_ui->btn_about->setToolTip(translator._("About"));
        m_ui->lbl_start->setText(translator._("Start"));
        m_ui->btn_add_download->setText(translator._("Add Download"));
        m_ui->btn_add_download->setDescription(translator._("Create a new video or audio download."));
        m_ui->btn_tag_music_library->setText(translator._("Tag Library"));
        m_ui->btn_tag_music_library->setDescription(translator._("Open a music library for tagging."));
        m_ui->btn_keyring->setText(translator._("Keyring"));
        m_ui->btn_keyring->setDescription(translator._("Manage credentials for your websites."));
        m_ui->btn_whats_new->setText(translator._("What's New?"));
    }

    void HomePage::whats_new()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        QMessageBox message{ this };
        message.setIcon(QMessageBox::Information);
        message.setWindowTitle(translator._("What's New?"));
        message.setText(translator._("What's New?"));
        message.setTextFormat(Qt::MarkdownText);
        message.setInformativeText(QString::fromStdString(application::State::instance().product().changelog()));
        message.setStandardButtons(QMessageBox::Ok);
        message.exec();
    }
}
