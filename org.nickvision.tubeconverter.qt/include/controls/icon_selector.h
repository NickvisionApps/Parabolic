#ifndef ICONSELECTOR_H
#define ICONSELECTOR_H

#include <QLineEdit>
#include <QListWidget>
#include <QListWidgetItem>
#include <QSize>
#include <QString>
#include <QWidget>
#include <oclero/qlementine/widgets/PopoverButton.hpp>

namespace parabolic::qt::controls
{
    class IconSelector : public oclero::qlementine::PopoverButton
    {
        Q_OBJECT
        Q_PROPERTY(QString path READ path WRITE setPath NOTIFY pathChanged)

    public:
        IconSelector(QWidget* parent = nullptr);
        ~IconSelector() override = default;
        IconSelector(const IconSelector&) = delete;
        IconSelector(IconSelector&&) = delete;
        [[nodiscard]] const QString& path() const;
        void setPath(const QString& path);
        [[nodiscard]] QSize sizeHint() const override;
        IconSelector& operator=(const IconSelector&) = delete;
        IconSelector& operator=(IconSelector&&) = delete;

    Q_SIGNALS:
        void pathChanged(const QString& path);

    private:
        Q_SLOT void popup();
        Q_SLOT void search(const QString& query);
        Q_SLOT void select(QListWidgetItem* item);
        Q_SLOT void translate();
        QString m_path;
        QLineEdit* m_search{ nullptr };
        QListWidget* m_icons{ nullptr };
    };
}

#endif
