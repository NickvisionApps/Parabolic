// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#include <oclero/qlementine/widgets/EmptyState.hpp>

#include <oclero/qlementine/widgets/IconWidget.hpp>
#include <oclero/qlementine/widgets/Label.hpp>

#include <QChildEvent>
#include <QPointer>
#include <QVBoxLayout>

namespace oclero::qlementine {
namespace {
constexpr auto contentSpacing = 12;
constexpr auto defaultIconExtent = 48;
} // namespace

EmptyState::EmptyState(QWidget* parent)
  : QWidget(parent) {
  _layout = new QVBoxLayout(this);
  _layout->setSpacing(contentSpacing);
  _layout->addStretch();

  _iconWidget = new IconWidget(QIcon(), QSize(defaultIconExtent, defaultIconExtent), this);
  _iconWidget->hide();
  _layout->addWidget(_iconWidget, 0, Qt::AlignHCenter);

  _titleLabel = new Label(QString(), TextRole::H4, this);
  _titleLabel->setAlignment(Qt::AlignCenter);
  _titleLabel->hide();
  _layout->addWidget(_titleLabel);

  _descriptionLabel = new Label(QString(), TextRole::Subtitle, this);
  _descriptionLabel->setAlignment(Qt::AlignCenter);
  _descriptionLabel->setWordWrap(true);
  _descriptionLabel->hide();
  _layout->addWidget(_descriptionLabel);

  _layout->addStretch();

  QObject::connect(_iconWidget, &IconWidget::iconChanged, this, &EmptyState::iconChanged);
  QObject::connect(_iconWidget, &IconWidget::iconSizeChanged, this, &EmptyState::iconSizeChanged);
}

const QIcon& EmptyState::icon() const {
  return _iconWidget->icon();
}

void EmptyState::setIcon(const QIcon& icon) {
  _iconWidget->setIcon(icon);
  _iconWidget->setVisible(!icon.isNull());
}

const QSize& EmptyState::iconSize() const {
  return _iconWidget->iconSize();
}

void EmptyState::setIconSize(const QSize& iconSize) {
  _iconWidget->setIconSize(iconSize);
}

QString EmptyState::title() const {
  return _titleLabel->text();
}

void EmptyState::setTitle(const QString& title) {
  if (title != _titleLabel->text()) {
    _titleLabel->setText(title);
    _titleLabel->setVisible(!title.isEmpty());
    Q_EMIT titleChanged();
  }
}

QString EmptyState::description() const {
  return _descriptionLabel->text();
}

void EmptyState::setDescription(const QString& description) {
  if (description != _descriptionLabel->text()) {
    _descriptionLabel->setText(description);
    _descriptionLabel->setVisible(!description.isEmpty());
    Q_EMIT descriptionChanged();
  }
}

void EmptyState::childEvent(QChildEvent* evt) {
  QWidget::childEvent(evt);
  if (!evt->added() || !evt->child()->isWidgetType()) {
    return;
  }
  // The child isn't fully constructed yet: wait for the event loop to add it to the layout.
  QPointer<QWidget> child = static_cast<QWidget*>(evt->child());
  QMetaObject::invokeMethod(
    this,
    [this, child]() {
      if (child && child->parentWidget() == this && _layout->indexOf(child) < 0) {
        _layout->insertWidget(_layout->count() - 1, child, 0, Qt::AlignHCenter);
      }
    },
    Qt::QueuedConnection);
}
} // namespace oclero::qlementine
