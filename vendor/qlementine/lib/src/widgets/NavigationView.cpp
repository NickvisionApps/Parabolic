// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#include <oclero/qlementine/widgets/NavigationView.hpp>

#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/widgets/UnifiedWindow.hpp>

#include <QApplication>
#include <QEvent>
#include <QHBoxLayout>
#include <QPainter>
#include <QPainterPath>
#include <QPointer>
#include <QVBoxLayout>

#include <algorithm>
#include <cmath>

namespace oclero::qlementine {
namespace {
class SeparatorLine : public QWidget {
public:
  SeparatorLine(Qt::Orientation orientation, QWidget* parent)
    : QWidget(parent)
    , _orientation(orientation) {
    if (_orientation == Qt::Vertical) {
      setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Expanding);
    } else {
      setSizePolicy(QSizePolicy::Expanding, QSizePolicy::Fixed);
    }
  }

  QSize sizeHint() const override {
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    const auto width = qlementineStyle ? qlementineStyle->theme().borderWidth : 1;
    return _orientation == Qt::Vertical ? QSize{ width, 0 } : QSize{ 0, width };
  }

protected:
  void paintEvent(QPaintEvent*) override {
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    QPainter p(this);
    p.fillRect(rect(), qlementineStyle ? qlementineStyle->theme().borderColor : palette().color(QPalette::Mid));
  }

private:
  Qt::Orientation _orientation;
};

// Has the background of the sidebar.
class ContentFooter : public QWidget {
public:
  explicit ContentFooter(QWidget* parent)
    : QWidget(parent) {
    auto* layout = new QVBoxLayout(this);
    layout->setContentsMargins(0, 0, 0, 0);
  }

protected:
  void paintEvent(QPaintEvent*) override {
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    QPainter p(this);
    p.fillRect(
      rect(), qlementineStyle ? qlementineStyle->theme().backgroundColorMain2 : palette().color(QPalette::Window));
  }
};
// Rounds the corner of the pages between the sidebar and the footer, like the content of a UnifiedWindow.
class ContentCorner : public QWidget {
public:
  explicit ContentCorner(QWidget* parent)
    : QWidget(parent) {
    setAttribute(Qt::WA_TransparentForMouseEvents, true);
    setAttribute(Qt::WA_NoSystemBackground, true);
  }

protected:
  void paintEvent(QPaintEvent*) override {
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    const auto& backgroundColor =
      qlementineStyle ? qlementineStyle->theme().backgroundColorMain2 : palette().color(QPalette::Window);
    const auto& borderColor = qlementineStyle ? qlementineStyle->theme().borderColor : palette().color(QPalette::Mid);
    const auto borderWidth = qlementineStyle ? qlementineStyle->theme().borderWidth : 1;
    const auto full = QRectF(rect());
    const auto radius = full.width();

    // Background of the sidebar and the footer, outside of the rounded corner.
    QPainterPath shape;
    shape.moveTo(full.topLeft());
    shape.lineTo(full.topRight());
    shape.lineTo(full.bottomRight());
    shape.arcTo(QRectF(full.left(), full.bottom() - 2 * radius, 2 * radius, 2 * radius), 270, -90);
    shape.closeSubpath();
    QPainterPath corner;
    corner.addRect(full);
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    p.fillPath(corner.subtracted(shape), backgroundColor);

    // Border, joining the separators.
    const auto halfWidth = borderWidth / 2.;
    const auto inner = full.adjusted(halfWidth, 0., 0., -halfWidth);
    const auto innerRadius = std::max(0., radius - halfWidth);
    QPainterPath outline;
    outline.moveTo(inner.topLeft());
    outline.lineTo(inner.left(), inner.bottom() - innerRadius);
    outline.arcTo(QRectF(inner.left(), inner.bottom() - 2 * innerRadius, 2 * innerRadius, 2 * innerRadius), 180, 90);
    outline.lineTo(inner.bottomRight());
    p.setPen(QPen(borderColor, borderWidth));
    p.setBrush(Qt::NoBrush);
    p.drawPath(outline);
  }
};
} // namespace

NavigationView::NavigationView(QWidget* parent)
  : QWidget(parent)
  , _sidebar(new NavigationSidebar(this))
  , _separator(new SeparatorLine(Qt::Vertical, this))
  , _stackedWidget(new QStackedWidget(this))
  , _footerSeparator(new SeparatorLine(Qt::Horizontal, this))
  , _contentFooter(new ContentFooter(this)) {
  // Layout: the sidebar, then the pages above the footer.
  auto* pagesLayout = new QHBoxLayout();
  pagesLayout->setContentsMargins(0, 0, 0, 0);
  pagesLayout->setSpacing(0);
  pagesLayout->addWidget(_separator);
  pagesLayout->addWidget(_stackedWidget, 1);
  auto* contentLayout = new QVBoxLayout();
  contentLayout->setContentsMargins(0, 0, 0, 0);
  contentLayout->setSpacing(0);
  contentLayout->addLayout(pagesLayout, 1);
  contentLayout->addWidget(_footerSeparator);
  contentLayout->addWidget(_contentFooter);
  _footerSeparator->hide();
  _contentFooter->hide();
  auto* layout = new QHBoxLayout(this);
  layout->setContentsMargins(0, 0, 0, 0);
  layout->setSpacing(0);
  layout->addWidget(_sidebar);
  layout->addLayout(contentLayout, 1);

  // Above the pages and the separators.
  _contentCorner = new ContentCorner(this);
  _contentCorner->hide();
  _contentFooter->installEventFilter(this);
  _sidebar->installEventFilter(this);

  // Show the page of the selected item. Items without a page keep the current one.
  QObject::connect(_sidebar, &AbstractItemListWidget::currentIndexChanged, this, [this]() {
    if (auto* currentWidget = page(_sidebar->currentIndex())) {
      // When the focused widget is hidden with its page, Qt gives the focus to the next widget as if it was reached
      // with Tab, which shows its focus frame: keep the focus on the stack instead.
      const auto* previousWidget = _stackedWidget->currentWidget();
      const auto* focusWidget = QApplication::focusWidget();
      if (previousWidget && previousWidget != currentWidget && focusWidget
          && previousWidget->isAncestorOf(focusWidget)) {
        _stackedWidget->setFocus(Qt::OtherFocusReason);
      }
      _stackedWidget->setCurrentWidget(currentWidget);
    }
    Q_EMIT currentIndexChanged();
  });

  // The pages of removed items are owned by the view: delete them.
  QObject::connect(_sidebar, &NavigationSidebar::itemAboutToBeRemoved, this, [this](int index) {
    if (auto* removedWidget = page(index)) {
      removedWidget->deleteLater();
    }
  });
}

NavigationSidebar* NavigationView::sidebar() const {
  return _sidebar;
}

QStackedWidget* NavigationView::stackedWidget() const {
  return _stackedWidget;
}

int NavigationView::addPage(QWidget* page, const QString& text, const QIcon& icon, const QString& badge) {
  return _sidebar->addItem(text, icon, badge, makePageData(page));
}

int NavigationView::addBottomPage(QWidget* page, const QString& text, const QIcon& icon, const QString& badge) {
  return _sidebar->addBottomItem(text, icon, badge, makePageData(page));
}

int NavigationView::addChildPage(
  int parentIndex, QWidget* page, const QString& text, const QIcon& icon, const QString& badge) {
  const auto wasInStack = page && _stackedWidget->indexOf(page) != -1;
  auto* previousParent = page ? page->parentWidget() : nullptr;
  const auto index = _sidebar->addChildItem(parentIndex, text, icon, badge, makePageData(page));
  // The parent is invalid: give the page back, rather than keeping it without navigation item.
  if (index == -1 && page && !wasInStack) {
    _stackedWidget->removeWidget(page);
    page->setParent(previousParent);
  }
  return index;
}

void NavigationView::removePage(int index) {
  _sidebar->removeItem(index);
}

QWidget* NavigationView::page(int index) const {
  return _sidebar->getItemData(index).value<QPointer<QWidget>>().data();
}

QWidget* NavigationView::currentPage() const {
  return page(_sidebar->currentIndex());
}

int NavigationView::currentIndex() const {
  return _sidebar->currentIndex();
}

void NavigationView::setCurrentIndex(int index) {
  _sidebar->setCurrentIndex(index);
}

int NavigationView::autoCompactWidth() const {
  return _autoCompactWidth;
}

void NavigationView::setAutoCompactWidth(int width) {
  width = std::max(0, width);
  if (width != _autoCompactWidth) {
    _autoCompactWidth = width;
    if (_autoCompactWidth > 0) {
      _sidebar->setCompact(availableWidth() < _autoCompactWidth);
    }
    Q_EMIT autoCompactWidthChanged();
  }
}

QWidget* NavigationView::contentFooterWidget() const {
  return _contentFooterWidget.data();
}

void NavigationView::setContentFooterWidget(QWidget* widget) {
  if (widget == _contentFooterWidget.data()) {
    return;
  }

  delete _contentFooterWidget.data();

  _contentFooterWidget = widget;
  if (widget) {
    _contentFooter->layout()->addWidget(widget);
  }
  _footerSeparator->setVisible(widget != nullptr);
  _contentFooter->setVisible(widget != nullptr);
  updateContentCorner();
  Q_EMIT contentFooterWidgetChanged();
}

void NavigationView::resizeEvent(QResizeEvent* e) {
  QWidget::resizeEvent(e);

  if (_autoCompactWidth > 0) {
    _sidebar->setCompact(availableWidth() < _autoCompactWidth);
  }
}

void NavigationView::showEvent(QShowEvent* e) {
  QWidget::showEvent(e);
  updateSeparatorVisibility();
}

bool NavigationView::eventFilter(QObject* watched, QEvent* e) {
  if (watched == _sidebar && e->type() == QEvent::ParentChange) {
    updateSeparatorVisibility();
  } else if (watched == _contentFooter && (e->type() == QEvent::Move || e->type() == QEvent::Resize)) {
    updateContentCorner();
  }
  return QWidget::eventFilter(watched, e);
}

void NavigationView::updateSeparatorVisibility() {
  _separator->setVisible(_sidebar->parentWidget() == this && !qobject_cast<UnifiedWindow*>(window()));
  updateContentCorner();
}

void NavigationView::updateContentCorner() {
  // Only where the separator between the sidebar and the pages meets the one above the footer.
  const auto visible = !_separator->isHidden() && !_contentFooter->isHidden();
  _contentCorner->setVisible(visible);
  if (visible) {
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    const auto radius = qlementineStyle ? qlementineStyle->theme().borderRadius * 2. : 12.;
    const auto extent = static_cast<int>(std::ceil(radius));
    const auto bottom = _footerSeparator->geometry().bottom() + 1;
    _contentCorner->setGeometry(_separator->x(), bottom - extent, extent, extent);
    _contentCorner->raise();
  }
}

int NavigationView::availableWidth() const {
  // Compare with the width of the view, or of the window when the sidebar was moved out of the view, and not with the
  // width of the sidebar, to avoid flickering while the sidebar animates.
  return _sidebar->parentWidget() == this ? width() : window()->width();
}

QVariant NavigationView::makePageData(QWidget* page) {
  if (!page) {
    return {};
  }

  // The page must be in the stack before the item is added, because adding an item can select it.
  if (_stackedWidget->indexOf(page) == -1) {
    _stackedWidget->addWidget(page);
  }
  return QVariant::fromValue(QPointer<QWidget>(page));
}
} // namespace oclero::qlementine
