#include "views/splash_screen.h"
#include <QAbstractAnimation>
#include <QCheckBox>
#include <QColor>
#include <QEasingCurve>
#include <QEventLoop>
#include <QGuiApplication>
#include <QIcon>
#include <QLinearGradient>
#include <QPaintEvent>
#include <QPainter>
#include <QPainterPath>
#include <QPen>
#include <QPoint>
#include <QPointF>
#include <QPropertyAnimation>
#include <QPushButton>
#include <QRect>
#include <QScreen>
#include <QSize>
#include <QString>
#include <QTimer>
#include <QWidget>
#include <Qt>
#include "application.h"
#include "configuration.h"
#include "translation.h"
#include "ui_splash_screen.h"

namespace parabolic::qt::views
{
    SplashScreen::SplashScreen(QWidget* parent)
        : QWidget{ parent, Qt::Window | Qt::FramelessWindowHint },
          m_ui{ new Ui::SplashScreen() }
    {
        m_ui->setupUi(this);
        const application::Product& product{ application::State::instance().product() };
        const translation::Translator& translator{ application::State::instance().translator() };
        m_ui->lbl_icon->setPixmap(QIcon(":/org.nickvision.tubeconverter.svg").pixmap(QSize(96, 96), devicePixelRatioF()));
        m_ui->lbl_name->setText(QString::fromStdString(product.name()));
        m_ui->lbl_version->setText(QString::fromStdString(product.version().to_string()));
        m_ui->lbl_status->setText(QString::fromStdString(translator._("Starting application...")));
        m_ui->lbl_disclaimer_title->setText(translator._("Legal Copyright Disclaimer"));
        m_ui->lbl_disclaimer_text->setText(
                translator._("Videos on YouTube and other sites may be subject to DMCA protection. The authors of "
                             "Parabolic do not endorse, and are not responsible for, the use of this application in "
                             "means that will violate these laws."));
        m_ui->chk_disclaimer_hide->setText(translator._("Don't show this message again"));
        m_ui->btn_disclaimer_confirm->setText(translator._("I understand"));
        m_ui->lbl_copyright->setText(QString::fromUtf8("© 2021-2026 Nickvision"));
        setAttribute(Qt::WA_TranslucentBackground);
        setFixedSize(640, 400);
        move(QGuiApplication::primaryScreen()->availableGeometry().center() - rect().center());
    }

    SplashScreen::~SplashScreen()
    {
        delete m_ui;
    }

    void SplashScreen::run()
    {
        show();
        const translation::Translator& translator{ application::State::instance().translator() };
        configuration::Configuration& configuration{ application::State::instance().configuration() };
        if (configuration.show_disclaimer_on_startup())
        {
            QPoint shown{ m_ui->pnl_disclaimer->pos() };
            QPropertyAnimation slide{ m_ui->pnl_disclaimer, "pos" };
            slide.setDuration(350);
            slide.setEasingCurve(QEasingCurve::OutCubic);
            slide.setStartValue(QPoint{ shown.x(), height() });
            slide.setEndValue(shown);
            m_ui->pnl_disclaimer->show();
            slide.start();
            QEventLoop confirm_loop;
            connect(m_ui->btn_disclaimer_confirm, &QPushButton::clicked, &confirm_loop, &QEventLoop::quit);
            confirm_loop.exec();
            connect(&slide, &QPropertyAnimation::finished, &confirm_loop, &QEventLoop::quit);
            slide.setDirection(QAbstractAnimation::Backward);
            slide.start();
            confirm_loop.exec();
            m_ui->pnl_disclaimer->hide();
            configuration.set_show_disclaimer_on_startup(!m_ui->chk_disclaimer_hide->isChecked());
        }
        m_ui->lbl_status->setText(QString::fromStdString(translator._("Checking for updates...")));
        QEventLoop loop;
        QTimer::singleShot(5000, &loop, &QEventLoop::quit);
        loop.exec();
        close();
    }

    void SplashScreen::paintEvent(QPaintEvent*)
    {
        const int left_width{ 280 };
        QPainter painter{ this };
        painter.setRenderHint(QPainter::Antialiasing);
        painter.setRenderHint(QPainter::SmoothPixmapTransform);
        QPainterPath clip;
        clip.addRoundedRect(rect(), 14, 14);
        painter.setClipPath(clip);
        painter.fillRect(QRect{ 0, 0, left_width, height() }, palette().window());
        QLinearGradient gradient{ QPoint{ left_width, 0 }, QPoint{ width(), height() } };
        gradient.setColorAt(0.0, QColor{ 0x7a, 0x0b, 0x16 });
        gradient.setColorAt(0.55, QColor{ 0xb0, 0x16, 0x22 });
        gradient.setColorAt(1.0, QColor{ 0xd0, 0x2a, 0x30 });
        painter.fillRect(QRect{ left_width, 0, width() - left_width, height() }, gradient);
        painter.setClipRect(QRect{ left_width, 0, width() - left_width, height() });
        painter.setClipPath(clip, Qt::IntersectClip);
        painter.setPen(Qt::NoPen);
        painter.setBrush(QColor{ 255, 255, 255, 18 });
        painter.drawEllipse(QPointF{ width() - 40.0, 70.0 }, 110.0, 110.0);
        painter.setBrush(QColor{ 0xff, 0x8a, 0x70, 24 });
        painter.drawEllipse(QPointF{ left_width + 70.0, height() - 40.0 }, 90.0, 90.0);
        painter.setBrush(Qt::NoBrush);
        for (int i{ 0 }; i < 14; i++)
        {
            QPainterPath curve;
            curve.moveTo(left_width + (i * 12.0), height() + 10.0);
            curve.quadTo(left_width + ((width() - left_width) / 2.0) + (i * 4.0),
                         (-height() * 0.9) + (i * 22.0),
                         width() - (i * 8.0) + 20.0,
                         height() + 10.0);
            painter.setPen(QPen{ QColor{ 255, 255, 255, 24 + (i * 7) }, 1.5 });
            painter.drawPath(curve);
        }
    }
}
