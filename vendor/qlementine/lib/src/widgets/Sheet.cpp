// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#include <oclero/qlementine/widgets/Sheet.hpp>

#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/style/Theme.hpp>
#include <oclero/qlementine/utils/ImageUtils.hpp>
#include <oclero/qlementine/widgets/Label.hpp>

#include <QApplication>
#include <QDialogButtonBox>
#include <QEvent>
#include <QPainter>
#include <QPainterPath>
#include <QPushButton>
#include <QStyle>
#include <QTimer>
#include <QVBoxLayout>
#include <QVariantAnimation>

#include <cmath>
#include <functional>

namespace oclero::qlementine {
namespace {
constexpr auto contentPadding = 24;
constexpr auto contentSpacing = 16;
constexpr auto footerVerticalPadding = 16;
constexpr auto frameBorderWidth = 1.;
constexpr auto defaultFrameRadius = 12.;
constexpr auto dropShadowRadius = 24.;
constexpr auto dropShadowOffsetY = 8.;
constexpr auto dropShadowAlpha = 48;
constexpr auto backdropScaleFactor = 2;
constexpr auto backdropBlurRadius = 3.;
constexpr auto messageMinimumWidth = 400;

bool isWindowOpacitySupported() {
  // The Wayland platform plugin doesn't support window opacity.
  return !QApplication::platformName().startsWith(QLatin1String("wayland"));
}

// The window, blurred and dimmed, only where it is opaque, to keep its rounded corners and margins transparent.
QPixmap makeBackdrop(QWidget* window, const QColor& dimColor) {
  const auto snapshot = window->grab();
  const auto blurredSnapshot = getBlurredPixmap(
    snapshot.scaled(snapshot.size() / backdropScaleFactor, Qt::IgnoreAspectRatio, Qt::SmoothTransformation),
    backdropBlurRadius);
  QPixmap backdrop(snapshot.size());
  backdrop.setDevicePixelRatio(snapshot.devicePixelRatio());
  backdrop.fill(Qt::transparent);
  const auto backdropRect = QRectF(QPointF(0., 0.), snapshot.deviceIndependentSize());
  QPainter backdropPainter(&backdrop);
  backdropPainter.setRenderHint(QPainter::SmoothPixmapTransform, true);
  backdropPainter.drawPixmap(backdropRect, snapshot, QRectF(snapshot.rect()));
  backdropPainter.drawPixmap(backdropRect, blurredSnapshot, QRectF(blurredSnapshot.rect()));
  backdropPainter.fillRect(backdropRect, dimColor);
  backdropPainter.setCompositionMode(QPainter::CompositionMode_DestinationIn);
  backdropPainter.drawPixmap(backdropRect, snapshot, QRectF(snapshot.rect()));
  backdropPainter.end();
  return backdrop;
}

// Draws above the children of the Sheet, with the given function.
class SheetFrameOverlay : public QWidget {
public:
  SheetFrameOverlay(QWidget* parent, std::function<void(QPainter&)> paint)
    : QWidget(parent)
    , _paint(std::move(paint)) {
    setAttribute(Qt::WA_TransparentForMouseEvents, true);
    setAttribute(Qt::WA_NoSystemBackground, true);
  }

protected:
  void paintEvent(QPaintEvent*) override {
    QPainter p(this);
    p.setRenderHint(QPainter::Antialiasing, true);
    _paint(p);
  }

private:
  std::function<void(QPainter&)> _paint;
};

class SheetOverlay : public QWidget {
public:
  SheetOverlay(const QPixmap& backdrop, QWidget* parent)
    : QWidget(parent)
    , _backdrop(backdrop) {}

  void setOpacity(qreal opacity) {
    _opacity = opacity;
    update();
  }

  void setBackdrop(const QPixmap& backdrop) {
    _backdrop = backdrop;
    update();
  }

protected:
  void paintEvent(QPaintEvent*) override {
    QPainter p(this);
    p.setOpacity(_opacity);
    p.setRenderHint(QPainter::SmoothPixmapTransform, true);
    p.drawPixmap(rect(), _backdrop);
  }

private:
  QPixmap _backdrop;
  qreal _opacity{ 0. };
};
} // namespace

Sheet::Sheet(QWidget* parent)
  : QDialog(parent) {
  setWindowFlag(Qt::FramelessWindowHint, true);
  setWindowFlag(Qt::NoDropShadowWindowHint, true);
#ifdef __APPLE__
  // The system hides tool windows while the application is inactive, rather than keeping them above other applications.
  setWindowFlag(Qt::Tool, true);
#endif
  setAttribute(Qt::WA_TranslucentBackground, true);
  setModal(true);

  _layout = new QVBoxLayout(this);
  _layout->setSpacing(0);
  _layout->setContentsMargins(shadowMargins());

  _bodyLayout = new QVBoxLayout();
  _bodyLayout->setSpacing(contentSpacing);
  _layout->addLayout(_bodyLayout, 1);

  _titleLabel = new Label(QString(), TextRole::H4, this);
  _titleLabel->hide();
  _bodyLayout->addWidget(_titleLabel);
  updateBodyMargins();

  _buttonBox = new QDialogButtonBox(this);
  _buttonBox->setContentsMargins(contentPadding, footerVerticalPadding, contentPadding, footerVerticalPadding);
  _primaryButton = _buttonBox->addButton(QString(), QDialogButtonBox::AcceptRole);
  _secondaryButton = _buttonBox->addButton(QString(), QDialogButtonBox::ActionRole);
  _closeButton = _buttonBox->addButton(QString(), QDialogButtonBox::RejectRole);
  for (auto* button : { _primaryButton, _secondaryButton, _closeButton }) {
    button->setAutoDefault(false);
    button->hide();
  }
  _layout->addWidget(_buttonBox);
  updateButtons();

  _opacityAnimation = new QVariantAnimation(this);
  _opacityAnimation->setStartValue(0.);
  _opacityAnimation->setEndValue(1.);
  _opacityAnimation->setDuration(style()->styleHint(QStyle::SH_Widget_Animation_Duration));
  QObject::connect(_opacityAnimation, &QVariantAnimation::valueChanged, this, [this](const QVariant& value) {
    const auto opacity = value.toDouble();
    if (isWindowOpacitySupported()) {
      setWindowOpacity(opacity);
    }
    if (_overlay) {
      static_cast<SheetOverlay*>(_overlay.data())->setOpacity(opacity);
    }
  });

  QObject::connect(_primaryButton, &QPushButton::clicked, this, [this]() {
    Q_EMIT primaryButtonClicked();
    if (_primaryButtonClosesSheet) {
      done(static_cast<int>(Result::Primary));
    }
  });
  QObject::connect(_secondaryButton, &QPushButton::clicked, this, [this]() {
    Q_EMIT secondaryButtonClicked();
    if (_secondaryButtonClosesSheet) {
      done(static_cast<int>(Result::Secondary));
    }
  });
  QObject::connect(_closeButton, &QPushButton::clicked, this, [this]() {
    Q_EMIT closeButtonClicked();
    reject();
  });

  // When the content fills the Sheet, it would cover the rounded corners and the border of the frame: erase the
  // content outside of the rounded frame, then draw the frame again there.
  _frameOverlay = new SheetFrameOverlay(this, [this](QPainter& p) {
    const auto frameRect = QRectF(rect().marginsRemoved(shadowMargins()));
    const auto radius = frameRadius();
    QPainterPath innerPath;
    innerPath.addRoundedRect(frameRect.marginsRemoved({ frameBorderWidth, frameBorderWidth, frameBorderWidth,
                               frameBorderWidth }),
      radius - frameBorderWidth, radius - frameBorderWidth);
    QPainterPath ringPath;
    ringPath.addRect(frameRect);
    p.setClipPath(ringPath.subtracted(innerPath));
    p.setCompositionMode(QPainter::CompositionMode_Source);
    p.fillRect(rect(), Qt::transparent);
    p.setCompositionMode(QPainter::CompositionMode_SourceOver);
    paintFrame(p);
  });
  _frameOverlay->setVisible(!_contentMarginsEnabled);
}

Sheet::~Sheet() {
  delete _overlay.data();
}

Sheet::Result Sheet::showMessage(QWidget* parent, const QString& title, const QString& message,
  const QString& primaryButtonText, const QString& closeButtonText, const QString& secondaryButtonText,
  Qt::TextFormat textFormat) {
  Sheet sheet(parent);
  sheet.setTitle(title);
  auto* messageLabel = new Label(message, TextRole::Default);
  messageLabel->setTextFormat(textFormat);
  messageLabel->setWordWrap(true);
  messageLabel->setOpenExternalLinks(true);
  messageLabel->setMinimumWidth(messageMinimumWidth);
  sheet.setContentWidget(messageLabel);
  sheet.setPrimaryButtonText(primaryButtonText);
  sheet.setSecondaryButtonText(secondaryButtonText);
  sheet.setCloseButtonText(closeButtonText);
  return static_cast<Result>(sheet.exec());
}

QString Sheet::title() const {
  return _titleLabel->text();
}

void Sheet::setTitle(const QString& title) {
  if (title != _titleLabel->text()) {
    _titleLabel->setText(title);
    _titleLabel->setVisible(!title.isEmpty());
    setWindowTitle(title);
    Q_EMIT titleChanged();
  }
}

QWidget* Sheet::contentWidget() const {
  return _contentWidget;
}

void Sheet::setContentWidget(QWidget* widget) {
  if (widget != _contentWidget) {
    if (_contentWidget) {
      _bodyLayout->removeWidget(_contentWidget);
      _contentWidget->deleteLater();
    }
    _contentWidget = widget;
    if (_contentWidget) {
      _contentWidget->setParent(this);
      _bodyLayout->addWidget(_contentWidget, 1);
      _frameOverlay->raise();
    }
    Q_EMIT contentWidgetChanged();
  }
}

QString Sheet::primaryButtonText() const {
  return _primaryButton->text();
}

void Sheet::setPrimaryButtonText(const QString& text) {
  if (text != _primaryButton->text()) {
    _primaryButton->setText(text);
    _primaryButton->setVisible(!text.isEmpty());
    updateButtons();
    Q_EMIT primaryButtonTextChanged();
  }
}

QString Sheet::secondaryButtonText() const {
  return _secondaryButton->text();
}

void Sheet::setSecondaryButtonText(const QString& text) {
  if (text != _secondaryButton->text()) {
    _secondaryButton->setText(text);
    _secondaryButton->setVisible(!text.isEmpty());
    updateButtons();
    Q_EMIT secondaryButtonTextChanged();
  }
}

QString Sheet::closeButtonText() const {
  return _closeButton->text();
}

void Sheet::setCloseButtonText(const QString& text) {
  if (text != _closeButton->text()) {
    _closeButton->setText(text);
    _closeButton->setVisible(!text.isEmpty());
    updateButtons();
    Q_EMIT closeButtonTextChanged();
  }
}

bool Sheet::primaryButtonEnabled() const {
  return _primaryButton->isEnabled();
}

void Sheet::setPrimaryButtonEnabled(bool enabled) {
  if (enabled != _primaryButton->isEnabled()) {
    _primaryButton->setEnabled(enabled);
    Q_EMIT primaryButtonEnabledChanged();
  }
}

bool Sheet::secondaryButtonEnabled() const {
  return _secondaryButton->isEnabled();
}

void Sheet::setSecondaryButtonEnabled(bool enabled) {
  if (enabled != _secondaryButton->isEnabled()) {
    _secondaryButton->setEnabled(enabled);
    Q_EMIT secondaryButtonEnabledChanged();
  }
}

bool Sheet::primaryButtonClosesSheet() const {
  return _primaryButtonClosesSheet;
}

void Sheet::setPrimaryButtonClosesSheet(bool closes) {
  if (closes != _primaryButtonClosesSheet) {
    _primaryButtonClosesSheet = closes;
    Q_EMIT primaryButtonClosesSheetChanged();
  }
}

bool Sheet::secondaryButtonClosesSheet() const {
  return _secondaryButtonClosesSheet;
}

void Sheet::setSecondaryButtonClosesSheet(bool closes) {
  if (closes != _secondaryButtonClosesSheet) {
    _secondaryButtonClosesSheet = closes;
    Q_EMIT secondaryButtonClosesSheetChanged();
  }
}

Sheet::Button Sheet::defaultButton() const {
  return _defaultButton;
}

void Sheet::setDefaultButton(Button button) {
  if (button != _defaultButton) {
    _defaultButton = button;
    updateButtons();
    Q_EMIT defaultButtonChanged();
  }
}

bool Sheet::overlayEnabled() const {
  return _overlayEnabled;
}

void Sheet::setOverlayEnabled(bool enabled) {
  if (enabled != _overlayEnabled) {
    _overlayEnabled = enabled;
    Q_EMIT overlayEnabledChanged();
  }
}

bool Sheet::contentMarginsEnabled() const {
  return _contentMarginsEnabled;
}

void Sheet::setContentMarginsEnabled(bool enabled) {
  if (enabled != _contentMarginsEnabled) {
    _contentMarginsEnabled = enabled;
    updateBodyMargins();
    _frameOverlay->setVisible(!_contentMarginsEnabled);
    _frameOverlay->raise();
    Q_EMIT contentMarginsEnabledChanged();
  }
}

void Sheet::showEvent(QShowEvent* evt) {
  // QDialogButtonBox makes its first accept button the default one when shown.
  updateButtons();

  // Cover the Sheet that is already open, if any, rather than the parent window.
  auto* window = parentWidget() ? parentWidget()->window() : nullptr;
  auto* openSheet = qobject_cast<Sheet*>(QApplication::activeModalWidget());
  if (openSheet && openSheet != this) {
    window = openSheet;
  }
  // The overlay is shown after the first paint, so that building it doesn't delay the Sheet.
  _overlayTarget = window;
  _overlayPending = _overlayEnabled && window && !_overlay;

  if (_opacityAnimation->duration() > 0) {
    if (isWindowOpacitySupported()) {
      setWindowOpacity(0.);
    }
    _opacityAnimation->start();
  }

  QDialog::showEvent(evt);
  centerOnWindow();
}

void Sheet::showOverlay() {
  auto* window = _overlayTarget.data();
  if (window && isVisible() && !_overlay) {
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    const auto dimColor = qlementineStyle ? qlementineStyle->theme().shadowColor1 : QColor(0, 0, 0, 32);
    const auto backdrop = makeBackdrop(window, dimColor);
    window->installEventFilter(this);
    auto* overlay = new SheetOverlay(backdrop, window);
    const auto animating = _opacityAnimation->state() == QAbstractAnimation::Running;
    overlay->setOpacity(animating ? _opacityAnimation->currentValue().toDouble() : 1.);
    overlay->setGeometry(window->rect());
    overlay->show();
    overlay->raise();
    _overlay = overlay;
  }
}

void Sheet::updateOverlay() {
  auto* overlay = static_cast<SheetOverlay*>(_overlay.data());
  if (overlay) {
    // Hidden only while grabbing the window, without being repainted in between.
    const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
    const auto dimColor = qlementineStyle ? qlementineStyle->theme().shadowColor1 : QColor(0, 0, 0, 32);
    overlay->hide();
    overlay->setBackdrop(makeBackdrop(overlay->parentWidget(), dimColor));
    overlay->show();
    overlay->raise();
  }
}

void Sheet::hideEvent(QHideEvent* evt) {
  _overlayPending = false;
  _opacityAnimation->stop();
  if (_overlay) {
    _overlay->parentWidget()->removeEventFilter(this);
    delete _overlay.data();
  }
  QDialog::hideEvent(evt);
}

void Sheet::paintEvent(QPaintEvent*) {
  QPainter p(this);
  p.setRenderHint(QPainter::Antialiasing, true);
  paintFrame(p);

  if (_overlayPending) {
    _overlayPending = false;
    QMetaObject::invokeMethod(this, &Sheet::showOverlay, Qt::QueuedConnection);
  }
}

qreal Sheet::frameRadius() const {
  const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
  return qlementineStyle ? qlementineStyle->theme().borderRadius * 2. : defaultFrameRadius;
}

void Sheet::paintFrame(QPainter& p) {
  const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style());
  const auto radius = frameRadius();
  const auto& backgroundColor =
    qlementineStyle ? qlementineStyle->menuBackgroundColor() : palette().color(QPalette::Base);
  const auto& footerColor =
    qlementineStyle ? qlementineStyle->theme().backgroundColorMain2 : palette().color(QPalette::Window);
  const auto& borderColor = qlementineStyle ? qlementineStyle->menuBorderColor() : palette().color(QPalette::Mid);
  const auto frameRect = QRectF(rect().marginsRemoved(shadowMargins()));

  // Drop shadow, drawn instead of the system one, which has a hard edge on translucent windows.
  if (_shadowPixmap.isNull()) {
    const auto pixelRatio = devicePixelRatioF();
    QPixmap framePixmap((frameRect.size() * pixelRatio).toSize());
    framePixmap.setDevicePixelRatio(pixelRatio);
    framePixmap.fill(Qt::transparent);
    {
      QPainter framePainter(&framePixmap);
      framePainter.setRenderHint(QPainter::Antialiasing, true);
      framePainter.setPen(Qt::NoPen);
      framePainter.setBrush(Qt::black);
      framePainter.drawRoundedRect(QRectF(QPointF(0., 0.), frameRect.size()), radius, radius);
    }
    _shadowPixmap = getDropShadowPixmap(framePixmap, dropShadowRadius, QColor(0, 0, 0, dropShadowAlpha));
  }
  const auto shadowPadding = blurRadiusNecessarySpace(dropShadowRadius);
  p.drawPixmap(frameRect.topLeft() + QPointF(-shadowPadding, -shadowPadding + dropShadowOffsetY), _shadowPixmap);

  // Background.
  QPainterPath framePath;
  framePath.addRoundedRect(frameRect, radius, radius);
  p.setPen(Qt::NoPen);
  p.setBrush(backgroundColor);
  p.drawPath(framePath);

  // Footer, behind the buttons, with a separator line on top.
  if (_buttonBox->isVisible()) {
    const auto footerTop = static_cast<qreal>(_buttonBox->geometry().top());
    p.save();
    p.setClipPath(framePath, Qt::IntersectClip);
    p.fillRect(QRectF(frameRect.left(), footerTop, frameRect.width(), frameRect.bottom() - footerTop), footerColor);
    p.setPen(QPen(borderColor, frameBorderWidth));
    p.drawLine(QPointF(frameRect.left(), footerTop + frameBorderWidth / 2.),
      QPointF(frameRect.right(), footerTop + frameBorderWidth / 2.));
    p.restore();
  }

  // Border.
  const auto halfBorderWidth = frameBorderWidth / 2.;
  p.setPen(QPen(borderColor, frameBorderWidth));
  p.setBrush(Qt::NoBrush);
  p.drawRoundedRect(frameRect.marginsRemoved({ halfBorderWidth, halfBorderWidth, halfBorderWidth, halfBorderWidth }),
    radius - halfBorderWidth, radius - halfBorderWidth);
}

void Sheet::resizeEvent(QResizeEvent* evt) {
  _shadowPixmap = {};
  _frameOverlay->setGeometry(rect());
  QDialog::resizeEvent(evt);
  if (isVisible()) {
    centerOnWindow();
  }
}

void Sheet::changeEvent(QEvent* evt) {
  if (evt->type() == QEvent::PaletteChange || evt->type() == QEvent::StyleChange) {
    _shadowPixmap = {};
    update();
    // The window behind follows the new theme too: update its copy once it has changed, then once its color
    // animations are over.
    if (_overlay) {
      QTimer::singleShot(0, this, &Sheet::updateOverlay);
      QTimer::singleShot(style()->styleHint(QStyle::SH_Widget_Animation_Duration) * 2, this, &Sheet::updateOverlay);
    }
  }
  QDialog::changeEvent(evt);
}

bool Sheet::eventFilter(QObject* watched, QEvent* evt) {
  if (_overlay && watched == _overlay->parentWidget()) {
    const auto type = evt->type();
    if (type == QEvent::Resize) {
      _overlay->setGeometry(_overlay->parentWidget()->rect());
    }
    if (type == QEvent::Resize || type == QEvent::LayoutRequest || type == QEvent::ChildAdded
        || type == QEvent::Show) {
      // The window may raise its own children while handling the event: raise the overlay after it.
      auto* overlay = _overlay.data();
      QMetaObject::invokeMethod(overlay, [overlay]() { overlay->raise(); }, Qt::QueuedConnection);
    }
  }
  return QDialog::eventFilter(watched, evt);
}

QMargins Sheet::shadowMargins() const {
  const auto spaceForShadow = blurRadiusNecessarySpace(dropShadowRadius);
  return {
    spaceForShadow,
    static_cast<int>(std::ceil(spaceForShadow - dropShadowOffsetY)),
    spaceForShadow,
    static_cast<int>(std::ceil(spaceForShadow + dropShadowOffsetY)),
  };
}

void Sheet::centerOnWindow() {
  // Center the visible frame, without the shadow margins, on the window, even when the Sheet changes size.
  if (const auto* window = parentWidget() ? parentWidget()->window() : nullptr) {
    auto windowRect = window->geometry();
    if (const auto* windowSheet = qobject_cast<const Sheet*>(window)) {
      windowRect = windowRect.marginsRemoved(windowSheet->shadowMargins());
    }
    const auto frameCenter = rect().marginsRemoved(shadowMargins()).center();
    move(windowRect.center() - frameCenter);
  }
}

void Sheet::updateBodyMargins() {
  // Without content margins, only the title keeps them, and the content leaves room for the border only.
  const auto borderMargin = static_cast<int>(std::ceil(frameBorderWidth));
  const auto margin = _contentMarginsEnabled ? contentPadding : borderMargin;
  _bodyLayout->setContentsMargins(margin, margin, margin, margin);
  const auto titleMargin = contentPadding - margin;
  _titleLabel->setContentsMargins(titleMargin, titleMargin, titleMargin, 0);
}

void Sheet::updateButtons() {
  // The close button is the default one when it is the only one.
  const auto closeButtonOnly = _primaryButton->isHidden() && _secondaryButton->isHidden() && !_closeButton->isHidden();
  _primaryButton->setDefault(_defaultButton == Button::Primary);
  _secondaryButton->setDefault(_defaultButton == Button::Secondary);
  _closeButton->setDefault(_defaultButton == Button::Close || closeButtonOnly);
  _buttonBox->setVisible(!_primaryButton->isHidden() || !_secondaryButton->isHidden() || !_closeButton->isHidden());
}
} // namespace oclero::qlementine
