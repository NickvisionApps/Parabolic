// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#include <oclero/qlementine/widgets/ColorEditor.hpp>

#include <oclero/qlementine/style/QlementineStyle.hpp>
#include <oclero/qlementine/widgets/LineEdit.hpp>
#include <oclero/qlementine/widgets/ColorButton.hpp>
#include <oclero/qlementine/utils/ColorUtils.hpp>

#include <QEvent>
#include <QFontMetrics>
#include <QHBoxLayout>
#include <QPainter>
#include <QStyleOptionFrame>
#include <QtMath>

namespace oclero::qlementine {
namespace {
constexpr auto hexPrefix = QLatin1Char('#');
constexpr auto hexDigitCount = 8;
constexpr auto qtTextMargin = 2; // QLineEdit's internal horizontal margin on each side.

class HexColorLineEdit final : public LineEdit {
public:
  explicit HexColorLineEdit(QWidget* parent)
    : LineEdit(parent) {
    setLayoutDirection(Qt::LeftToRight);
    refreshFontSource();
    updatePrefixMargin();
  }

  QSize sizeHint() const override {
    const auto height = LineEdit::sizeHint().height();
    const QFontMetricsF metrics(font());
    auto textWidth = metrics.horizontalAdvance(placeholderText());
    for (const auto digit : QStringLiteral("0123456789abcdefABCDEF")) {
      const auto separateWidth = hexDigitCount * metrics.horizontalAdvance(digit);
      const auto repeatedWidth = metrics.horizontalAdvance(QString(hexDigitCount, digit));
      textWidth = qMax(textWidth, qMax(separateWidth, repeatedWidth));
    }

    QStyleOptionFrame option;
    initStyleOption(&option);
    const auto* currentStyle = style();
    const auto margins = textMargins();
    const auto cursorWidth = currentStyle->pixelMetric(QStyle::PM_TextCursorWidth, &option, this);
    const auto width = qCeil(textWidth) + margins.left() + margins.right() + 2 * qtTextMargin + cursorWidth;
    option.rect = QRect(0, 0, width, height);
    const auto contents = currentStyle->subElementRect(QStyle::SE_LineEditContents, &option, this);
    return { width + option.rect.width() - contents.width(), height };
  }

protected:
  void paintEvent(QPaintEvent* event) override {
    LineEdit::paintEvent(event);

    QStyleOptionFrame option;
    initStyleOption(&option);
    auto prefixRect = style()->subElementRect(QStyle::SE_LineEditContents, &option, this);
    prefixRect.setLeft(prefixRect.left() + qtTextMargin);
    prefixRect.setWidth(textMargins().left());
    QPainter painter(this);
    painter.setPen(option.palette.color(QPalette::Text));
    painter.drawText(prefixRect, Qt::AlignLeft | Qt::AlignVCenter, QString(hexPrefix));
  }

  void changeEvent(QEvent* event) override {
    LineEdit::changeEvent(event);
    if (event->type() == QEvent::StyleChange) {
      refreshFontSource();
    } else if (event->type() == QEvent::FontChange) {
      updatePrefixMargin();
    }
  }

private:
  void updatePrefixMargin() {
    setTextMargins(qCeil(QFontMetricsF(font()).horizontalAdvance(hexPrefix)), 0, 0, 0);
  }

  void refreshFontSource() {
    disconnect(_themeChangedConnection);
    if (const auto* qlementineStyle = qobject_cast<const QlementineStyle*>(style())) {
      _themeChangedConnection = connect(qlementineStyle, &QlementineStyle::themeChanged, this, [this]() {
        setUseMonoSpaceFont(true);
        updateGeometry();
      });
    } else {
      _themeChangedConnection = {};
    }
    setUseMonoSpaceFont(true);
  }

  QMetaObject::Connection _themeChangedConnection;
};
} // namespace

ColorEditor::ColorEditor(QWidget* parent)
  : QWidget(parent) {
  setup(Qt::black);
}

ColorEditor::ColorEditor(const QColor& color, QWidget* parent)
  : QWidget(parent) {
  setup(color);
}

void ColorEditor::setup(const QColor& initialColor) {
  setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Fixed);
  auto* layout = new QHBoxLayout(this);
  layout->setContentsMargins(0, 0, 0, 0);

  // Button to see and choose a RGBA color.
  _colorButton = new ColorButton(this);
  _colorButton->setColor(initialColor);
  layout->addWidget(_colorButton);

  // LineEdit with an hex representation of the RGBA color.
  _lineEdit = new HexColorLineEdit(this);
  _lineEdit->setPlaceholderText(QStringLiteral("RRGGBBAA"));
  _lineEdit->setMaxLength(hexDigitCount + 1); // Allow pasting a value with its own leading '#'.
  _lineEdit->setSizePolicy(QSizePolicy::Fixed, QSizePolicy::Fixed);
  syncLineEditFromButton();
  layout->addWidget(_lineEdit);

  // Connect widgets together.
  QObject::connect(_colorButton, &ColorButton::colorChanged, this, [this]() {
    syncLineEditFromButton();
    Q_EMIT colorChanged();
  });

  QObject::connect(_colorButton, &ColorButton::colorModeChanged, this, [this]() {
    syncLineEditFromButton();
    Q_EMIT colorModeChanged();
  });


  QObject::connect(_lineEdit, &QLineEdit::editingFinished, this, [this]() {
    const auto text = _lineEdit->text();
    const auto colorOptional =
      qlementine::tryGetColorFromHexaString(text.startsWith(hexPrefix) ? text : hexPrefix + text);
    const auto validString = colorOptional.has_value();
    _lineEdit->setStatus(validString ? qlementine::Status::Default : qlementine::Status::Error);
    if (validString) {
      QSignalBlocker blocker(_colorButton);
      _colorButton->setColor(colorOptional.value());

      // Ensure the lineEdit's text is correctly formatted (lowercase, etc.).
      syncLineEditFromButton();
    }
  });
}

const QColor& ColorEditor::color() const {
  return _colorButton->color();
}

void ColorEditor::setColor(const QColor& color) {
  _colorButton->setColor(color);
  // Sync even if the color hasn't changed, to clear any previous wrong string.
  syncLineEditFromButton();
}


ColorMode ColorEditor::colorMode() const {
  return _colorButton->colorMode();
}

void ColorEditor::setColorMode(ColorMode mode) {
  _colorButton->setColorMode(mode);
}

void ColorEditor::syncLineEditFromButton() {
  QSignalBlocker blocker(_lineEdit);
  switch (_colorButton->colorMode()) {
    case ColorMode::RGB:
      _lineEdit->setText(qlementine::toHexRGB(_colorButton->color()).mid(1));
      break;
    case ColorMode::RGBA:
      _lineEdit->setText(qlementine::toHexRGBA(_colorButton->color()).mid(1));
      break;
    default:
      break;
  }
}
} // namespace oclero::qlementine
