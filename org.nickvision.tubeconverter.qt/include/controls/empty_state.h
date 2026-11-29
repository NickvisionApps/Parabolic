#ifndef EMPTYSTATE_H
#define EMPTYSTATE_H

#include <QChildEvent>
#include <QIcon>
#include <QSize>
#include <QString>
#include <QVBoxLayout>
#include <QWidget>
#include <oclero/qlementine/widgets/IconWidget.hpp>
#include <oclero/qlementine/widgets/Label.hpp>

namespace parabolic::qt::controls
{
    class EmptyState : public QWidget
    {
        Q_OBJECT
        Q_PROPERTY(QIcon icon READ icon WRITE setIcon)
        Q_PROPERTY(QSize iconSize READ iconSize WRITE setIconSize)
        Q_PROPERTY(QString title READ title WRITE setTitle)
        Q_PROPERTY(QString description READ description WRITE setDescription)

    public:
        EmptyState(QWidget* parent = nullptr);
        ~EmptyState() override = default;
        EmptyState(const EmptyState&) = delete;
        EmptyState(EmptyState&&) = delete;
        [[nodiscard]] const QIcon& icon() const;
        void setIcon(const QIcon& icon);
        [[nodiscard]] const QSize& iconSize() const;
        void setIconSize(const QSize& icon_size);
        [[nodiscard]] QString title() const;
        void setTitle(const QString& title);
        [[nodiscard]] QString description() const;
        void setDescription(const QString& description);
        EmptyState& operator=(const EmptyState&) = delete;
        EmptyState& operator=(EmptyState&&) = delete;

    protected:
        void childEvent(QChildEvent* event) override;

    private:
        bool m_ready{ false };
        QVBoxLayout* m_layout{ nullptr };
        oclero::qlementine::IconWidget* m_icon{ nullptr };
        oclero::qlementine::Label* m_title{ nullptr };
        oclero::qlementine::Label* m_description{ nullptr };
    };
}

#endif
