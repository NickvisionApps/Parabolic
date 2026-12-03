#include "controls/empty_state.h"
#include <QChildEvent>
#include <QIcon>
#include <QMetaObject>
#include <QPointer>
#include <QSize>
#include <QString>
#include <QVBoxLayout>
#include <QWidget>
#include <Qt>
#include <oclero/qlementine/Common.hpp>
#include <oclero/qlementine/widgets/IconWidget.hpp>
#include <oclero/qlementine/widgets/Label.hpp>

namespace parabolic::qt::controls
{
    EmptyState::EmptyState(QWidget* parent)
        : QWidget{ parent },
          m_layout{ new QVBoxLayout(this) },
          m_icon{ new oclero::qlementine::IconWidget(this) },
          m_title{ new oclero::qlementine::Label(QString(), oclero::qlementine::TextRole::H4, this) },
          m_description{ new oclero::qlementine::Label(QString(), oclero::qlementine::TextRole::Caption, this) }
    {
        m_layout->setSpacing(12);
        m_layout->addStretch();
        m_layout->addWidget(m_icon, 0, Qt::AlignHCenter);
        m_layout->addWidget(m_title);
        m_layout->addWidget(m_description);
        m_layout->addStretch();
        m_icon->setIconSize(QSize(48, 48));
        m_icon->hide();
        m_title->setAlignment(Qt::AlignCenter);
        m_title->hide();
        m_description->setAlignment(Qt::AlignCenter);
        m_description->setWordWrap(true);
        m_description->hide();
    }

    const QIcon& EmptyState::icon() const
    {
        return m_icon->icon();
    }

    void EmptyState::setIcon(const QIcon& icon)
    {
        m_icon->setIcon(icon);
        m_icon->setVisible(!icon.isNull());
    }

    const QSize& EmptyState::iconSize() const
    {
        return m_icon->iconSize();
    }

    void EmptyState::setIconSize(const QSize& icon_size)
    {
        m_icon->setIconSize(icon_size);
    }

    QString EmptyState::title() const
    {
        return m_title->text();
    }

    void EmptyState::setTitle(const QString& title)
    {
        m_title->setText(title);
        m_title->setVisible(!title.isEmpty());
    }

    QString EmptyState::description() const
    {
        return m_description->text();
    }

    void EmptyState::setDescription(const QString& description)
    {
        m_description->setText(description);
        m_description->setVisible(!description.isEmpty());
    }

    void EmptyState::childEvent(QChildEvent* event)
    {
        QWidget::childEvent(event);
        if (!event->added() || !event->child()->isWidgetType())
        {
            return;
        }
        QPointer<QWidget> child{ static_cast<QWidget*>(event->child()) };
        QMetaObject::invokeMethod(
                this,
                [this, child]
                {
                    if (child && m_layout->indexOf(child) < 0)
                    {
                        m_layout->insertWidget(m_layout->count() - 1, child, 0, Qt::AlignHCenter);
                    }
                },
                Qt::QueuedConnection);
    }
}
