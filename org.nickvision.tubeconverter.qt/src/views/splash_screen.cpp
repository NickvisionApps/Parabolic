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
#include <QRectF>
#include <QScreen>
#include <QSize>
#include <QString>
#include <QTimer>
#include <QWidget>
#include <Qt>
#include <array>
#include <cstdint>
#include "application.h"
#include "configuration.h"
#include "translation.h"
#include "ui_splash_screen.h"

namespace
{
    enum class IconType : std::uint8_t
    {
        Download,
        Video,
        Audio,
        Waveform
    };

    struct Icon
    {
        IconType type;
        double x;
        double y;
        double size;
        double angle;
        int alpha;
    };
}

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
        m_ui->lbl_description->setText(QString::fromStdString(product.description()));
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
    }

    SplashScreen::~SplashScreen()
    {
        delete m_ui;
    }

    void SplashScreen::run()
    {
        const translation::Translator& translator{ application::State::instance().translator() };
        configuration::Configuration& configuration{ application::State::instance().configuration() };
        configuration::WindowGeometry geometry{ configuration.window_geometry() };
        QScreen* screen{ QGuiApplication::screenAt(
                QPoint{ geometry.x() + (geometry.width() / 2), geometry.y() + (geometry.height() / 2) }) };
        move((screen != nullptr ? screen : QGuiApplication::primaryScreen())->availableGeometry().center() - rect().center());
        show();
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
        QTimer::singleShot(500, &loop, &QEventLoop::quit);
        loop.exec();
        close();
    }

    void SplashScreen::paintEvent(QPaintEvent* /*event*/)
    {
        static constexpr std::array<Icon, 9> ICONS{
            { { .type = IconType::Download, .x = 340.0, .y = 70.0, .size = 46.0, .angle = -12.0, .alpha = 110 },
              { .type = IconType::Video, .x = 560.0, .y = 62.0, .size = 56.0, .angle = 10.0, .alpha = 110 },
              { .type = IconType::Audio, .x = 460.0, .y = 150.0, .size = 44.0, .angle = 14.0, .alpha = 100 },
              { .type = IconType::Waveform, .x = 596.0, .y = 170.0, .size = 50.0, .angle = 0.0, .alpha = 100 },
              { .type = IconType::Video, .x = 336.0, .y = 206.0, .size = 42.0, .angle = -8.0, .alpha = 95 },
              { .type = IconType::Download, .x = 520.0, .y = 252.0, .size = 52.0, .angle = 8.0, .alpha = 105 },
              { .type = IconType::Audio, .x = 598.0, .y = 312.0, .size = 48.0, .angle = -10.0, .alpha = 110 },
              { .type = IconType::Waveform, .x = 392.0, .y = 326.0, .size = 44.0, .angle = 0.0, .alpha = 95 },
              { .type = IconType::Video, .x = 484.0, .y = 352.0, .size = 38.0, .angle = 12.0, .alpha = 100 } }
        };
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
        for (const Icon& icon : ICONS)
        {
            const QColor color{ 255, 255, 255, icon.alpha };
            QPainterPath shape;
            QPainterPath fill;
            switch (icon.type)
            {
            case IconType::Download:
                shape.moveTo(0, -30);
                shape.lineTo(0, 15);
                shape.moveTo(-18, -3);
                shape.lineTo(0, 15);
                shape.lineTo(18, -3);
                shape.moveTo(-30, 10);
                shape.lineTo(-30, 32);
                shape.lineTo(30, 32);
                shape.lineTo(30, 10);
                break;
            case IconType::Video:
                shape.addRoundedRect(QRectF{ -38, -26, 76, 52 }, 10, 10);
                fill.moveTo(-8, -12);
                fill.lineTo(14, 0);
                fill.lineTo(-8, 12);
                fill.closeSubpath();
                break;
            case IconType::Audio:
                shape.moveTo(2, 18);
                shape.lineTo(2, -30);
                shape.quadTo(34, -26, 20, -2);
                fill.addEllipse(QPointF{ -12, 20 }, 14, 10);
                break;
            case IconType::Waveform:
                for (int bar{ 0 }; bar < 5; bar++)
                {
                    const double half{ 10.0 + (((bar * 3) % 5) * 7.0) };
                    shape.moveTo((bar - 2) * 14.0, -half);
                    shape.lineTo((bar - 2) * 14.0, half);
                }
                break;
            }
            painter.save();
            painter.translate(icon.x, icon.y);
            painter.rotate(icon.angle);
            painter.scale(icon.size / 100.0, icon.size / 100.0);
            painter.setPen(QPen{ color, 7.0, Qt::SolidLine, Qt::RoundCap, Qt::RoundJoin });
            painter.drawPath(shape);
            painter.fillPath(fill, color);
            painter.restore();
        }
    }
}
