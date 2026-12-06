// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#pragma once


#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/style/Delegates.hpp>

#include <QStyledItemDelegate>
#include <QEvent>
#include <QObject>
#include <QComboBox>
#include <QTreeView>
#include <QAbstractItemView>
#include <QChildEvent>
#include <QScreen>

#include <utility>
#include <vector>

namespace oclero::qlementine {

/// Returns true if the delegate is a default Qt delegate (not a custom subclass).
inline bool isDefaultItemDelegate(const QAbstractItemDelegate* delegate) {
  if (!delegate)
    return true;
  const auto* meta = delegate->metaObject();
  return meta == &QStyledItemDelegate::staticMetaObject || meta == &QItemDelegate::staticMetaObject
         || QByteArray(meta->className()) == "QComboMenuDelegate";
}

// Event filter for the item view in the QComboBox's popup.
// The popup height is left to QComboBox::showPopup(), which already fits the rows,
// takes the container's contents margins into account and clamps to the screen.
class ComboboxItemViewFilter : public QObject {
public:
  ~ComboboxItemViewFilter() override = default;

  ComboboxItemViewFilter(QComboBox* comboBox, QAbstractItemView* view)
    : QObject(view)
    , _comboBox(comboBox)
    , _view(view) {
    _view->installEventFilter(this);

    if (auto* viewport = _view->viewport()) {
      viewport->installEventFilter(this);
    }

    auto* comboBoxPopup = _view->parentWidget();
    comboBoxPopup->installEventFilter(this);
    _comboBox->installEventFilter(this);

    if (const auto* treeView = qobject_cast<QTreeView*>(_view)) {
      QObject::connect(treeView, &QTreeView::expanded, this, &ComboboxItemViewFilter::fitPopupHeightToTree);
      QObject::connect(treeView, &QTreeView::collapsed, this, &ComboboxItemViewFilter::fitPopupHeightToTree);
    }

    fixViewGeometry();
  }

protected:
  bool eventFilter(QObject* watchedObject, QEvent* evt) override {
    switch (evt->type()) {
      case QEvent::Type::ChildAdded: {
        if (watchedObject == _comboBox) {
          const auto* childEvent = static_cast<QChildEvent*>(evt);
          const auto* child = childEvent->child();
          if (child == _comboBox->view()) {
            if (auto* qlementine = qobject_cast<QlementineStyle*>(_comboBox->style())) {
              if (isDefaultItemDelegate(_comboBox->itemDelegate())) {
                _comboBox->setItemDelegate(new ComboBoxDelegate(_comboBox, *qlementine));
              }
            }
          }
        }
      } break;
      case QEvent::Type::Show:
        fixViewGeometry();
        break;
      case QEvent::Type::Resize:
        if (watchedObject == _comboBox) {
          fixViewGeometry();
        }
        break;
      default:
        break;
    }
    return false;
  }

private:
  void fixViewGeometry() const {
    if (!_comboBox)
      return;

    auto* view = _comboBox->view();
    if (!view)
      return;

    const auto* qlementineStyle = qobject_cast<QlementineStyle*>(_comboBox->style());
    if (!qlementineStyle)
      return;

    const auto& theme = qlementineStyle->theme();
    const auto isTreeView = view->inherits("QTreeView");
    const auto hMargin = qlementineStyle->pixelMetric(QStyle::PM_MenuHMargin);
    const auto shadowWidth = theme.spacing;
    const auto borderWidth = theme.borderWidth;

    // Width.
    const auto absoluteMinWidth = theme.controlHeightLarge * (isTreeView ? 2 : 1);
    const auto absoluteMaxWidth = theme.controlHeightLarge * 24;
    const auto* treeView = qobject_cast<const QTreeView*>(view);
    const auto contentWidth = treeView ? treeContentWidth(treeView) : view->sizeHintForColumn(0);
    const auto width = std::min(absoluteMaxWidth, std::max({
                                                    _comboBox->width(),
                                                    contentWidth,
                                                    absoluteMinWidth,
                                                  }))
                       + shadowWidth * 2 + hMargin * 2 + borderWidth * 2;
    view->setFixedWidth(width);

    // Height: only a minimum for trees, so that collapsed trees remain usable.
    // QComboBox::showPopup() takes the container's minimum size into account.
    if (isTreeView) {
      view->setMinimumHeight(theme.controlHeightLarge * 5);
    }

    // Only fix the width: resizing the height here would override QComboBox::showPopup().
    if (auto* popup = view->parentWidget()) {
      const auto margins = popup->contentsMargins();
      const auto popupWidth = width + margins.left() + margins.right();
      if (popup->width() != popupWidth) {
        popup->resize(popupWidth, popup->height());
      }
    }
  }

  // QTreeView::sizeHintForColumn() only considers the rows currently laid out, so items inside
  // collapsed branches would be elided once expanded. Measure the whole tree instead, so that
  // the popup width doesn't depend on the expanded state.
  int treeContentWidth(const QTreeView* treeView) const {
    const auto* model = treeView->model();
    if (!model)
      return 0;

    const auto column = _comboBox->modelColumn();
    const auto indentation = treeView->indentation();
    const auto rootLevel = treeView->rootIsDecorated() ? 1 : 0;
    auto width = 0;

    std::vector<std::pair<QModelIndex, int>> parents{ { treeView->rootIndex(), rootLevel } };
    while (!parents.empty()) {
      const auto [parent, level] = parents.back();
      parents.pop_back();

      const auto rowCount = model->rowCount(parent);
      for (auto row = 0; row < rowCount; ++row) {
        if (treeView->isRowHidden(row, parent))
          continue;

        const auto index = model->index(row, column, parent);
        width = std::max(width, treeView->sizeHintForIndex(index).width() + level * indentation);

        const auto firstColumnIndex = index.siblingAtColumn(0);
        if (model->hasChildren(firstColumnIndex)) {
          parents.emplace_back(firstColumnIndex, level + 1);
        }
      }
    }
    return width;
  }

  // QComboBox doesn't resize its popup when a tree branch is expanded or collapsed.
  void fitPopupHeightToTree() const {
    const auto* treeView = qobject_cast<QTreeView*>(_view);
    auto* popup = _view ? _view->parentWidget() : nullptr;
    if (!treeView || !popup || !popup->isVisible() || !_comboBox)
      return;

    auto contentHeight = 0;
    for (auto index = treeView->indexAt(QPoint(0, 0)); index.isValid(); index = treeView->indexBelow(index)) {
      contentHeight += std::max(0, treeView->sizeHintForIndex(index).height());
    }

    // Same computation as QComboBox::showPopup().
    const auto popupMargins = popup->contentsMargins();
    const auto viewMargins = _view->contentsMargins();
    const auto vMargin = _comboBox->style()->pixelMetric(QStyle::PM_MenuVMargin, nullptr, _comboBox);
    auto geometry = popup->geometry();
    auto height = contentHeight + popupMargins.top() + popupMargins.bottom() + viewMargins.top() + viewMargins.bottom()
                  + vMargin * 2;
    height = std::max(height, popup->minimumHeight());

    if (const auto* screen = popup->screen()) {
      const auto available = screen->availableGeometry();
      height = std::min(height, available.height());
      geometry.setHeight(height);
      if (geometry.bottom() > available.bottom()) {
        geometry.moveBottom(available.bottom());
      }
    } else {
      geometry.setHeight(height);
    }
    popup->setGeometry(geometry);
  }

  QComboBox* _comboBox{ nullptr };
  QAbstractItemView* _view{ nullptr };
};

class ComboboxFilter : public QObject {
public:
  ~ComboboxFilter() override = default;

  explicit ComboboxFilter(QComboBox* comboBox)
    : QObject(comboBox)
    , _comboBox(comboBox) {
    if (const auto* view = comboBox->view()) {
      if (auto* popup = view->parentWidget()) {
        popup->installEventFilter(this);
      }
    }
  }

  bool eventFilter(QObject* watchedObject, QEvent* evt) override {
    switch (evt->type()) {
      // This is the only way we found to know when the QComboBox's view has changed.
      case QEvent::ChildAdded: {
        const auto* childEvent = static_cast<QChildEvent*>(evt);
        const auto* child = childEvent->child();
        auto* view = _comboBox->view();
        if (view && child == view) {
          if (auto* qlementine = qobject_cast<QlementineStyle*>(_comboBox->style())) {
            if (isDefaultItemDelegate(_comboBox->itemDelegate())) {
              _comboBox->setItemDelegate(new ComboBoxDelegate(_comboBox, *qlementine));
            }

            // A view given to QComboBox::setView() may have been polished before being reparented
            // into the popup, so it lacks the popup-specific polish (e.g. ComboboxItemViewFilter,
            // which was deleted along with the previous view). Polish it again.
            qlementine->unpolish(view);
            qlementine->polish(view);
          }

          // if (const auto* treeView = qobject_cast<QTreeView*>(child)) {
          //   QObject::connect(treeView, &QTreeView::expanded, this, [this]() {
          //     // &ComboboxItemViewFilter::fixViewGeometry
          //     qDebug() << "expanded";
          //     fixViewGeometry();

          //   });
          // }
        }
      } break;
      default:
        break;
    }

    return QObject::eventFilter(watchedObject, evt);
  }

private:
  QComboBox* _comboBox{ nullptr };
};
} // namespace oclero::qlementine
