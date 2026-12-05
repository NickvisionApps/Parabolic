// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#pragma once

#include <oclero/qlementine/qlementine_export.h>

#include <QDialog>
#include <QPixmap>
#include <QPointer>

class QDialogButtonBox;
class QPainter;
class QPushButton;
class QVariantAnimation;
class QVBoxLayout;

namespace oclero::qlementine {
class Label;

/// A modal dialog without title bar, with rounded corners and a drop shadow, that dims and blurs its parent window
/// while it is open. It shows an optional title, a content widget and up to three buttons: primary, secondary and
/// close. Unlike a Popover, it doesn't close when clicking outside of it.
class QLEMENTINE_EXPORT Sheet : public QDialog {
  Q_OBJECT

  Q_PROPERTY(QString title READ title WRITE setTitle NOTIFY titleChanged)
  Q_PROPERTY(
    QString primaryButtonText READ primaryButtonText WRITE setPrimaryButtonText NOTIFY primaryButtonTextChanged)
  Q_PROPERTY(QString secondaryButtonText READ secondaryButtonText WRITE setSecondaryButtonText NOTIFY
      secondaryButtonTextChanged)
  Q_PROPERTY(QString closeButtonText READ closeButtonText WRITE setCloseButtonText NOTIFY closeButtonTextChanged)
  Q_PROPERTY(bool primaryButtonEnabled READ primaryButtonEnabled WRITE setPrimaryButtonEnabled NOTIFY
      primaryButtonEnabledChanged)
  Q_PROPERTY(bool secondaryButtonEnabled READ secondaryButtonEnabled WRITE setSecondaryButtonEnabled NOTIFY
      secondaryButtonEnabledChanged)
  Q_PROPERTY(bool primaryButtonClosesSheet READ primaryButtonClosesSheet WRITE setPrimaryButtonClosesSheet NOTIFY
      primaryButtonClosesSheetChanged)
  Q_PROPERTY(bool secondaryButtonClosesSheet READ secondaryButtonClosesSheet WRITE setSecondaryButtonClosesSheet NOTIFY
      secondaryButtonClosesSheetChanged)
  Q_PROPERTY(oclero::qlementine::Sheet::Button defaultButton READ defaultButton WRITE setDefaultButton NOTIFY
      defaultButtonChanged)
  Q_PROPERTY(bool overlayEnabled READ overlayEnabled WRITE setOverlayEnabled NOTIFY overlayEnabledChanged)
  Q_PROPERTY(bool contentMarginsEnabled READ contentMarginsEnabled WRITE setContentMarginsEnabled NOTIFY
      contentMarginsEnabledChanged)

public:
  /// Value returned by exec(). Primary is QDialog::Accepted and None is QDialog::Rejected.
  enum class Result {
    None = QDialog::Rejected,
    Primary = QDialog::Accepted,
    Secondary,
  };
  Q_ENUM(Result)

  /// Button triggered by the Enter key.
  enum class Button {
    None,
    Primary,
    Secondary,
    Close,
  };
  Q_ENUM(Button)

  explicit Sheet(QWidget* parent = nullptr);
  ~Sheet() override;

  /// Shows a Sheet with a title and a word-wrapped message, waits for it to close and returns the clicked button.
  /// A button is hidden when its text is empty.
  static Result showMessage(QWidget* parent, const QString& title, const QString& message,
    const QString& primaryButtonText, const QString& closeButtonText = {}, const QString& secondaryButtonText = {},
    Qt::TextFormat textFormat = Qt::AutoText);

  /// Title shown above the content with the H4 text role. An empty title hides it.
  QString title() const;
  Q_SLOT void setTitle(const QString& title);

  /// Widget shown between the title and the buttons. The Sheet takes its ownership.
  QWidget* contentWidget() const;
  void setContentWidget(QWidget* widget);
  Q_SIGNAL void contentWidgetChanged();

  /// Text of the primary button, which closes the Sheet with Result::Primary. An empty text hides the button.
  QString primaryButtonText() const;
  Q_SLOT void setPrimaryButtonText(const QString& text);

  /// Text of the secondary button, which closes the Sheet with Result::Secondary. An empty text hides the button.
  QString secondaryButtonText() const;
  Q_SLOT void setSecondaryButtonText(const QString& text);

  /// Text of the close button, which closes the Sheet with Result::None. An empty text hides the button.
  QString closeButtonText() const;
  Q_SLOT void setCloseButtonText(const QString& text);

  /// Whether the primary button can be clicked. Defaults to true.
  bool primaryButtonEnabled() const;
  Q_SLOT void setPrimaryButtonEnabled(bool enabled);

  /// Whether the secondary button can be clicked. Defaults to true.
  bool secondaryButtonEnabled() const;
  Q_SLOT void setSecondaryButtonEnabled(bool enabled);

  /// Whether clicking the primary button closes the Sheet. When false, only primaryButtonClicked() is emitted and
  /// done() must be called to close it. Defaults to true.
  bool primaryButtonClosesSheet() const;
  Q_SLOT void setPrimaryButtonClosesSheet(bool closes);

  /// Whether clicking the secondary button closes the Sheet. When false, only secondaryButtonClicked() is emitted
  /// and done() must be called to close it. Defaults to true.
  bool secondaryButtonClosesSheet() const;
  Q_SLOT void setSecondaryButtonClosesSheet(bool closes);

  /// Button triggered by the Enter key, and highlighted. Defaults to Button::Primary. The close button is always the
  /// default one when it is the only button shown.
  Button defaultButton() const;
  Q_SLOT void setDefaultButton(Button button);

  /// Whether the parent window is dimmed and blurred while the Sheet is open. Defaults to true.
  bool overlayEnabled() const;
  Q_SLOT void setOverlayEnabled(bool enabled);

  /// Whether the content widget is inset by the padding of the Sheet. When false, it fills the Sheet above the buttons,
  /// clipped to its rounded corners, for content with its own layout, such as a NavigationView. Defaults to true.
  bool contentMarginsEnabled() const;
  Q_SLOT void setContentMarginsEnabled(bool enabled);

Q_SIGNALS:
  void titleChanged();
  void primaryButtonTextChanged();
  void secondaryButtonTextChanged();
  void closeButtonTextChanged();
  void primaryButtonEnabledChanged();
  void secondaryButtonEnabledChanged();
  void primaryButtonClosesSheetChanged();
  void secondaryButtonClosesSheetChanged();
  void defaultButtonChanged();
  void overlayEnabledChanged();
  void contentMarginsEnabledChanged();
  void primaryButtonClicked();
  void secondaryButtonClicked();
  void closeButtonClicked();

protected:
  void showEvent(QShowEvent* evt) override;
  void hideEvent(QHideEvent* evt) override;
  void paintEvent(QPaintEvent* evt) override;
  void resizeEvent(QResizeEvent* evt) override;
  void changeEvent(QEvent* evt) override;
  bool eventFilter(QObject* watched, QEvent* evt) override;

private:
  QMargins shadowMargins() const;
  void centerOnWindow();
  void updateBodyMargins();
  qreal frameRadius() const;
  void paintFrame(QPainter& p);
  void updateButtons();
  void showOverlay();
  void updateOverlay();

  QVBoxLayout* _layout{ nullptr };
  QVBoxLayout* _bodyLayout{ nullptr };
  Label* _titleLabel{ nullptr };
  QPointer<QWidget> _contentWidget;
  QDialogButtonBox* _buttonBox{ nullptr };
  QPushButton* _primaryButton{ nullptr };
  QPushButton* _secondaryButton{ nullptr };
  QPushButton* _closeButton{ nullptr };
  QPointer<QWidget> _overlay;
  QWidget* _frameOverlay{ nullptr };
  QPointer<QWidget> _overlayTarget;
  bool _overlayPending{ false };
  QVariantAnimation* _opacityAnimation{ nullptr };
  QPixmap _shadowPixmap;
  bool _primaryButtonClosesSheet{ true };
  bool _secondaryButtonClosesSheet{ true };
  Button _defaultButton{ Button::Primary };
  bool _overlayEnabled{ true };
  bool _contentMarginsEnabled{ true };
};
} // namespace oclero::qlementine
