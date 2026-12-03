#include "controls/icon_selector.h"
#include <QApplication>
#include <QDir>
#include <QDirIterator>
#include <QFileInfo>
#include <QFrame>
#include <QLineEdit>
#include <QList>
#include <QListView>
#include <QListWidget>
#include <QListWidgetItem>
#include <QMargins>
#include <QObject>
#include <QPushButton>
#include <QSize>
#include <QString>
#include <QVBoxLayout>
#include <QWidget>
#include <Qt>
#include <oclero/qlementine/icons/Icons16.hpp>
#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/widgets/Popover.hpp>
#include <oclero/qlementine/widgets/PopoverButton.hpp>
#include "app.h"
#include "application.h"
#include "helpers/translation_notifier.h"
#include "translation.h"

namespace parabolic::qt::controls
{
    IconSelector::IconSelector(QWidget* parent)
        : oclero::qlementine::PopoverButton{ parent },
          m_search{ new QLineEdit(this) },
          m_icons{ new QListWidget(this) }
    {
        QWidget* content{ new QWidget(this) };
        QVBoxLayout* layout{ new QVBoxLayout(content) };
        layout->setContentsMargins(0, 0, 0, 0);
        layout->setSpacing(8);
        layout->addWidget(m_search);
        layout->addWidget(m_icons);
        content->setFixedSize(360, 320);
        setPopoverContentWidget(content);
        popover()->setPadding(QMargins(8, 8, 8, 8));
        m_search->setClearButtonEnabled(true);
        m_search->addAction(oclero::qlementine::appStyle()->makeThemedIcon(
                                    oclero::qlementine::icons::iconPath(oclero::qlementine::icons::Icons16::Navigation_Search)),
                            QLineEdit::LeadingPosition);
        m_icons->setFrameShape(QFrame::NoFrame);
        m_icons->setIconSize(QSize(16, 16));
        m_icons->setMovement(QListView::Static);
        m_icons->setResizeMode(QListView::Adjust);
        m_icons->setGridSize(QSize(32, 32));
        m_icons->setViewMode(QListView::IconMode);
        m_icons->setUniformItemSizes(true);
        translate();
        connect(qobject_cast<App*>(QApplication::instance())->translation_notifier(),
                &helpers::TranslationNotifier::translation_changed,
                this,
                &IconSelector::translate);
        connect(this, &QPushButton::clicked, this, &IconSelector::popup);
        connect(m_search, &QLineEdit::textChanged, this, &IconSelector::search);
        connect(m_icons, &QListWidget::itemClicked, this, &IconSelector::select);
        connect(m_icons, &QListWidget::itemActivated, this, &IconSelector::select);
    }

    const QString& IconSelector::path() const
    {
        return m_path;
    }

    void IconSelector::setPath(const QString& path)
    {
        if (m_path == path)
        {
            return;
        }
        m_path = path;
        setIcon(oclero::qlementine::appStyle()->makeThemedIcon(m_path));
        pathChanged(m_path);
    }

    QSize IconSelector::sizeHint() const
    {
        QSize size{ oclero::qlementine::PopoverButton::sizeHint() };
        size.rwidth() += iconSize().width() + oclero::qlementine::appStyle()->theme().spacing;
        return size;
    }

    void IconSelector::popup()
    {
        if (m_icons->count() == 0)
        {
            QList<QString> paths;
            QDirIterator iterator{ ":/qlementine/icons/16", { "*.svg" }, QDir::Files, QDirIterator::Subdirectories };
            while (iterator.hasNext())
            {
                paths.push_back(iterator.next());
            }
            paths.sort();
            for (const QString& path : paths)
            {
                QFileInfo info{ path };
                QListWidgetItem* item{
                    new QListWidgetItem(oclero::qlementine::appStyle()->makeThemedIcon(path), QString(), m_icons)
                };
                item->setToolTip(info.dir().dirName() + "/" + info.completeBaseName().replace('-', ' '));
                item->setData(Qt::UserRole, path);
            }
        }
        m_search->clear();
        m_icons->setCurrentRow(-1);
        for (int i{ 0 }; i < m_icons->count(); i++)
        {
            if (m_icons->item(i)->data(Qt::UserRole).toString() == m_path)
            {
                m_icons->setCurrentRow(i);
                m_icons->scrollToItem(m_icons->item(i));
                break;
            }
        }
        m_search->setFocus();
    }

    void IconSelector::search(const QString& query)
    {
        for (int i{ 0 }; i < m_icons->count(); i++)
        {
            m_icons->item(i)->setHidden(!m_icons->item(i)->toolTip().contains(query, Qt::CaseInsensitive));
        }
    }

    void IconSelector::select(QListWidgetItem* item)
    {
        setPath(item->data(Qt::UserRole).toString());
        popover()->closePopover();
    }

    void IconSelector::translate()
    {
        m_search->setPlaceholderText(application::State::instance().translator()._("Search..."));
    }
}
