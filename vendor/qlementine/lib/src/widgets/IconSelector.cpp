// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#include <oclero/qlementine/widgets/IconSelector.hpp>

#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/style/Theme.hpp>
#include <oclero/qlementine/widgets/Popover.hpp>

#include <QDir>
#include <QDirIterator>
#include <QLineEdit>
#include <QListWidget>
#include <QVBoxLayout>

namespace oclero::qlementine {
namespace {
constexpr auto contentWidth = 360;
constexpr auto contentHeight = 320;
constexpr auto contentSpacing = 8;
constexpr auto popoverPadding = 8;
constexpr auto gridIconExtent = 16;
constexpr auto gridCellExtent = 32;
constexpr auto iconPathRole = Qt::UserRole;

QIcon makeIcon(const QWidget* widget, const QString& path, const QSize& size) {
  if (path.isEmpty()) {
    return {};
  }
  if (const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(widget->style())) {
    return qlementineStyle->makeThemedIcon(path, size);
  }
  return QIcon(path);
}
} // namespace

IconSelector::IconSelector(QWidget* parent)
  : PopoverButton(parent) {
  auto* content = new QWidget(this);
  content->setFixedSize(contentWidth, contentHeight);
  auto* contentLayout = new QVBoxLayout(content);
  contentLayout->setContentsMargins(0, 0, 0, 0);
  contentLayout->setSpacing(contentSpacing);

  _searchLineEdit = new QLineEdit(content);
  _searchLineEdit->setClearButtonEnabled(true);
  _searchLineEdit->setPlaceholderText(QStringLiteral("Search..."));
  const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
  const auto searchIcon = qlementineStyle ? qlementineStyle->makeThemedIconFromName(QStringLiteral("edit-find"))
                                          : QIcon::fromTheme(QStringLiteral("edit-find"));
  if (!searchIcon.isNull()) {
    _searchLineEdit->addAction(searchIcon, QLineEdit::LeadingPosition);
  }
  contentLayout->addWidget(_searchLineEdit);

  _listWidget = new QListWidget(content);
  _listWidget->setFrameShape(QFrame::NoFrame);
  _listWidget->setViewMode(QListView::IconMode);
  _listWidget->setMovement(QListView::Static);
  _listWidget->setResizeMode(QListView::Adjust);
  _listWidget->setUniformItemSizes(true);
  _listWidget->setIconSize(QSize(gridIconExtent, gridIconExtent));
  _listWidget->setGridSize(QSize(gridCellExtent, gridCellExtent));
  contentLayout->addWidget(_listWidget);

  setPopoverContentWidget(content);
  popover()->setPadding(QMargins(popoverPadding, popoverPadding, popoverPadding, popoverPadding));

  QObject::connect(popover(), &Popover::aboutToOpen, this, [this]() {
    if (_listWidget->count() == 0) {
      const auto directory = QDir(_iconDirectory);
      QStringList paths;
      QDirIterator iterator(_iconDirectory, { QStringLiteral("*.svg") }, QDir::Files, QDirIterator::Subdirectories);
      while (iterator.hasNext()) {
        paths.append(iterator.next());
      }
      paths.sort();
      for (const auto& path : paths) {
        auto name = directory.relativeFilePath(path);
        name.chop(4);
        name.replace(QLatin1Char('-'), QLatin1Char(' '));
        auto* item =
          new QListWidgetItem(makeIcon(this, path, QSize(gridIconExtent, gridIconExtent)), QString(), _listWidget);
        item->setToolTip(name);
        item->setData(iconPathRole, path);
      }
    }
    _searchLineEdit->clear();
    _listWidget->setCurrentRow(-1);
    for (auto i = 0; i < _listWidget->count(); ++i) {
      if (_listWidget->item(i)->data(iconPathRole).toString() == _iconPath) {
        _listWidget->setCurrentRow(i);
        break;
      }
    }
  });
  QObject::connect(popover(), &Popover::openedChanged, this, [this]() {
    if (popover()->isOpened()) {
      if (auto* currentItem = _listWidget->currentItem()) {
        _listWidget->scrollToItem(currentItem);
      }
      _searchLineEdit->setFocus();
    }
  });
  QObject::connect(_searchLineEdit, &QLineEdit::textChanged, this, [this](const QString& text) {
    for (auto i = 0; i < _listWidget->count(); ++i) {
      auto* item = _listWidget->item(i);
      item->setHidden(!item->toolTip().contains(text, Qt::CaseInsensitive));
    }
  });
  const auto selectItem = [this](QListWidgetItem* item) {
    setIconPath(item->data(iconPathRole).toString());
    popover()->closePopover();
  };
  QObject::connect(_listWidget, &QListWidget::itemClicked, this, selectItem);
  QObject::connect(_listWidget, &QListWidget::itemActivated, this, selectItem);
}

const QString& IconSelector::iconPath() const {
  return _iconPath;
}

void IconSelector::setIconPath(const QString& iconPath) {
  if (iconPath != _iconPath) {
    _iconPath = iconPath;
    setIcon(makeIcon(this, _iconPath, iconSize()));
    Q_EMIT iconPathChanged(_iconPath);
  }
}

const QString& IconSelector::iconDirectory() const {
  return _iconDirectory;
}

void IconSelector::setIconDirectory(const QString& iconDirectory) {
  if (iconDirectory != _iconDirectory) {
    _iconDirectory = iconDirectory;
    _listWidget->clear();
    Q_EMIT iconDirectoryChanged();
  }
}

QString IconSelector::searchPlaceholderText() const {
  return _searchLineEdit->placeholderText();
}

void IconSelector::setSearchPlaceholderText(const QString& text) {
  if (text != _searchLineEdit->placeholderText()) {
    _searchLineEdit->setPlaceholderText(text);
    Q_EMIT searchPlaceholderTextChanged();
  }
}

QSize IconSelector::sizeHint() const {
  // PopoverButton draws a menu indicator that its size hint doesn't account for.
  const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
  const auto spacing = qlementineStyle ? qlementineStyle->theme().spacing : 8;
  auto size = PopoverButton::sizeHint();
  size.rwidth() += iconSize().width() + spacing;
  return size;
}
} // namespace oclero::qlementine
