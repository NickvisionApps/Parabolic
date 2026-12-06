// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#include <oclero/qlementine/utils/DropShadowUtils.hpp>
#include <oclero/qlementine/utils/BlurUtils.hpp>
#include <oclero/qlementine/utils/PrimitiveUtils.hpp>

#include <QImage>
#include <QPainter>
#include <QPainterStateGuard>
#include <QPixmapCache>

#include <algorithm>
#include <array>
#include <cmath>
#include <cstdint>
#include <cstring>
#include <numeric>

namespace oclero::qlementine {
namespace {
// Blurs only the alpha channel (1 byte per pixel instead of 4), with padding around (in logical pixels).
QImage makeBlurredAlphaMask(QPixmap const& input, double blurRadius, int padding) {
  if (input.isNull())
    return {};

  const auto pixelRatio = input.devicePixelRatioF();
  const auto actualPadding = static_cast<int>(std::ceil(std::max(padding, 0) * pixelRatio));
  const auto extendedSize = input.size() + QSize{ 2 * actualPadding, 2 * actualPadding };
  const auto width = extendedSize.width();
  const auto height = extendedSize.height();
  QImage extendedAlpha(extendedSize, QImage::Format_Alpha8);
  if (extendedAlpha.isNull())
    return {};
  extendedAlpha.fill(0);
  extendedAlpha.setDevicePixelRatio(pixelRatio);

  {
    const auto source = input.toImage().convertToFormat(QImage::Format_Alpha8);
    if (source.isNull())
      return {};

    // Copy the source alpha into the padded image. BlurUtils honors each image's row stride.
    for (auto y = 0; y < source.height(); ++y) {
      const auto* sourceRow = source.constScanLine(y);
      auto* targetRow = extendedAlpha.scanLine(y + actualPadding) + actualPadding;
      std::memcpy(targetRow, sourceRow, static_cast<size_t>(source.width()));
    }
  }

  QImage horizontalTemporary(extendedSize, QImage::Format_Alpha8);
  QImage transposedAlpha(QSize{ height, width }, QImage::Format_Alpha8);
  QImage transposedTemporary(QSize{ height, width }, QImage::Format_Alpha8);
  if (horizontalTemporary.isNull() || transposedAlpha.isNull() || transposedTemporary.isNull())
    return {};

  horizontalTemporary.setDevicePixelRatio(pixelRatio);
  transposedAlpha.setDevicePixelRatio(pixelRatio);
  transposedTemporary.setDevicePixelRatio(pixelRatio);

  const auto sigma = blurRadius * pixelRatio / pixelToSigma;
  std::array<int, 3> boxes{};
  sigma_to_box_radius(boxes.data(), sigma, static_cast<int>(boxes.size()));

  auto currentStride = extendedAlpha.bytesPerLine();
  auto nextStride = horizontalTemporary.bytesPerLine();
  auto* current = extendedAlpha.bits();
  auto* next = horizontalTemporary.bits();
  for (const auto radius : boxes) {
    horizontal_blur<uint8_t, 1>(current, next, width, height, radius, currentStride, nextStride);
    std::swap(current, next);
    std::swap(currentStride, nextStride);
  }

  auto transposedStride = transposedAlpha.bytesPerLine();
  auto transposedTemporaryStride = transposedTemporary.bytesPerLine();
  flip_block<uint8_t, 1>(current, transposedAlpha.bits(), width, height, currentStride, transposedStride);

  current = transposedAlpha.bits();
  next = transposedTemporary.bits();
  for (const auto radius : boxes) {
    horizontal_blur<uint8_t, 1>(current, next, height, width, radius, transposedStride, transposedTemporaryStride);
    std::swap(current, next);
    std::swap(transposedStride, transposedTemporaryStride);
  }

  flip_block<uint8_t, 1>(current, extendedAlpha.bits(), height, width, transposedStride, extendedAlpha.bytesPerLine());
  return extendedAlpha;
}

QImage colorizeAlphaMask(QImage const& alphaMask, QColor const& color) {
  if (alphaMask.isNull())
    return {};

  const auto pixelRatio = alphaMask.devicePixelRatioF();
  QImage result(alphaMask.size(), QImage::Format_ARGB32_Premultiplied);
  result.setDevicePixelRatio(pixelRatio);
  result.fill(Qt::transparent);

  QPainter painter(&result);
  painter.drawImage(QPointF{}, alphaMask);
  painter.setCompositionMode(QPainter::CompositionMode_SourceIn);
  painter.fillRect(QRectF(QPointF{}, QSizeF(alphaMask.size()) / pixelRatio), color);
  return result;
}

QPixmap computeDropShadowPixmap(QPixmap const& input, double blurRadius, QColor const& color, int padding) {
  const auto pixelRatio = input.devicePixelRatioF();
  if (blurRadius * pixelRatio < .5) {
    QPixmap result(input.size());
    result.fill(Qt::transparent);
    result.setDevicePixelRatio(pixelRatio);
    return result;
  }

  const auto alphaMask = makeBlurredAlphaMask(input, blurRadius, padding);
  auto shadow = QPixmap::fromImage(colorizeAlphaMask(alphaMask, color));
  shadow.setDevicePixelRatio(pixelRatio);
  return shadow;
}

// Logical padding around a rounded rectangle shadow.
int rectDropShadowPadding(double blurRadius) {
  return blurRadiusNecessarySpace(blurRadius) * 2;
}

int rectDropShadowDevicePadding(double blurRadius, double pixelRatio) {
  // Same computation as makeBlurredAlphaMask().
  return static_cast<int>(std::ceil(rectDropShadowPadding(blurRadius) * pixelRatio));
}

// How far (in device pixels) the blur spreads a pixel, i.e. the sum of the box radiuses.
int blurDeviceExtent(double blurRadius, double pixelRatio) {
  const auto sigma = blurRadius * pixelRatio / pixelToSigma;
  std::array<int, 3> boxes{};
  sigma_to_box_radius(boxes.data(), sigma, static_cast<int>(boxes.size()));
  return std::max(0, std::accumulate(boxes.begin(), boxes.end(), 0));
}

// Blurs an opaque rounded rectangle of the given size (in device pixels).
QPixmap computeRoundedRectDropShadow(
  QSize const& deviceSize, double borderRadius, double blurRadius, QColor const& color, double pixelRatio) {
  QPixmap shapePixmap(deviceSize);
  shapePixmap.setDevicePixelRatio(pixelRatio);
  shapePixmap.fill(Qt::transparent);
  {
    // Opaque shape: the color is applied to the blurred alpha mask.
    QPainter p(&shapePixmap);
    drawRoundedRect(&p, QRectF(QPointF{}, QSizeF(deviceSize) / pixelRatio), Qt::black, borderRadius);
  }
  return computeDropShadowPixmap(shapePixmap, blurRadius, color, rectDropShadowPadding(blurRadius));
}

// Same as computeRoundedRectDropShadow(), but cached by size. Used when the shape is too small for the 9-patch.
QPixmap getCachedRoundedRectDropShadow(
  QSize const& deviceSize, double borderRadius, double blurRadius, QColor const& color, double pixelRatio) {
  const auto cacheKey = QStringLiteral("qlementine_rectDropShadow_%1_%2_%3_%4_%5_%6")
                          .arg(deviceSize.width())
                          .arg(deviceSize.height())
                          .arg(QString::number(borderRadius, 'g', 17))
                          .arg(QString::number(blurRadius, 'g', 17))
                          .arg(QString::number(color.rgba()))
                          .arg(QString::number(pixelRatio, 'g', 17));
  QPixmap result;
  if (!QPixmapCache::find(cacheKey, &result)) {
    result = computeRoundedRectDropShadow(deviceSize, borderRadius, blurRadius, color, pixelRatio);
    if (!result.isNull()) {
      QPixmapCache::insert(cacheKey, result);
    }
  }
  return result;
}

// Width (in device pixels) of the stretchable section of the 9-patch.
constexpr auto ninePatchMiddleSize = 4;

struct RoundedRectShadowNinePatch {
  // Square shadow of a rounded rectangle, with the correct device pixel ratio.
  QPixmap pixmap;
  // Size of the non-stretchable borders, from the pixmap edge (device pixels).
  int border{ 0 };
  // Padding around the shape (device pixels).
  int padding{ 0 };
};

// Distance (in device pixels) from the shape edge after which the blurred shadow becomes constant along it.
int ninePatchCornerSize(double borderRadius, double blurRadius, double pixelRatio) {
  return static_cast<int>(std::ceil(std::max(borderRadius, 0.) * pixelRatio))
         + blurDeviceExtent(blurRadius, pixelRatio);
}

RoundedRectShadowNinePatch getRoundedRectShadowNinePatch(
  double borderRadius, double blurRadius, QColor const& color, double pixelRatio) {
  RoundedRectShadowNinePatch result;
  const auto corner = ninePatchCornerSize(borderRadius, blurRadius, pixelRatio);
  result.padding = rectDropShadowDevicePadding(blurRadius, pixelRatio);
  result.border = result.padding + corner;

  // Only depends on the corners, not on the rectangle size: one cache entry is enough for all sizes.
  const auto cacheKey = QStringLiteral("qlementine_rectDropShadow9Patch_%1_%2_%3_%4")
                          .arg(QString::number(borderRadius, 'g', 17))
                          .arg(QString::number(blurRadius, 'g', 17))
                          .arg(QString::number(color.rgba()))
                          .arg(QString::number(pixelRatio, 'g', 17));
  if (!QPixmapCache::find(cacheKey, &result.pixmap)) {
    const auto shapeSize = 2 * corner + ninePatchMiddleSize;
    result.pixmap =
      computeRoundedRectDropShadow(QSize{ shapeSize, shapeSize }, borderRadius, blurRadius, color, pixelRatio);
    if (!result.pixmap.isNull()) {
      QPixmapCache::insert(cacheKey, result.pixmap);
    }
  }
  return result;
}

bool canUseNinePatch(QSizeF const& size, double borderRadius, double blurRadius, double pixelRatio) {
  // The stretchable section must exist, otherwise the corners would overlap.
  const auto minSize = 2 * ninePatchCornerSize(borderRadius, blurRadius, pixelRatio) + ninePatchMiddleSize;
  return size.width() * pixelRatio >= minSize && size.height() * pixelRatio >= minSize;
}

// rect is the shape's rectangle; the shadow overflows it by the padding.
void drawNinePatch(QPainter* p, QRectF const& rect, RoundedRectShadowNinePatch const& ninePatch, double pixelRatio) {
  const auto& pixmap = ninePatch.pixmap;
  const auto padding = ninePatch.padding / pixelRatio;
  const auto border = ninePatch.border / pixelRatio;
  const auto targetRect = rect.marginsAdded({ padding, padding, padding, padding });
  const std::array<qreal, 4> targetX{ targetRect.left(), targetRect.left() + border, targetRect.right() - border,
    targetRect.right() };
  const std::array<qreal, 4> targetY{ targetRect.top(), targetRect.top() + border, targetRect.bottom() - border,
    targetRect.bottom() };
  // Source rects are in device pixels.
  const std::array<qreal, 4> sourceX{ 0., static_cast<qreal>(ninePatch.border),
    static_cast<qreal>(pixmap.width() - ninePatch.border), static_cast<qreal>(pixmap.width()) };
  const std::array<qreal, 4> sourceY{ 0., static_cast<qreal>(ninePatch.border),
    static_cast<qreal>(pixmap.height() - ninePatch.border), static_cast<qreal>(pixmap.height()) };

  QPainterStateGuard stateGuard(p);
  // Avoid seams between adjacent slices.
  p->setRenderHint(QPainter::Antialiasing, false);
  for (auto row = 0; row < 3; ++row) {
    for (auto column = 0; column < 3; ++column) {
      const auto target =
        QRectF(QPointF{ targetX[column], targetY[row] }, QPointF{ targetX[column + 1], targetY[row + 1] });
      if (target.isEmpty())
        continue;
      const auto source =
        QRectF(QPointF{ sourceX[column], sourceY[row] }, QPointF{ sourceX[column + 1], sourceY[row + 1] });
      p->drawPixmap(target, pixmap, source);
    }
  }
}
} // namespace

QPixmap getDropShadowPixmap(QPixmap const& input, double blurRadius, QColor const& color) {
  if (input.isNull())
    return {};

  // Padding for one side, in logical pixels.
  return computeDropShadowPixmap(input, blurRadius, color, blurRadiusNecessarySpace(blurRadius));
}

QPixmap getDropShadowPixmap(QSize const& size, double borderRadius, double blurRadius, QColor const& color) {
  return getDropShadowPixmap(size, borderRadius, blurRadius, color, 1.);
}

QPixmap getDropShadowPixmap(
  QSize const& size, double borderRadius, double blurRadius, QColor const& color, double pixelRatio) {
  if (size.isEmpty() || !std::isfinite(pixelRatio) || pixelRatio <= 0.)
    return {};

  const auto deviceSize = QSize{ qRound(size.width() * pixelRatio), qRound(size.height() * pixelRatio) };
  if (blurRadius * pixelRatio < .5 || !canUseNinePatch(size, borderRadius, blurRadius, pixelRatio))
    return getCachedRoundedRectDropShadow(deviceSize, borderRadius, blurRadius, color, pixelRatio);

  const auto ninePatch = getRoundedRectShadowNinePatch(borderRadius, blurRadius, color, pixelRatio);
  if (ninePatch.pixmap.isNull())
    return {};

  const auto padding = ninePatch.padding;
  QPixmap result(deviceSize + QSize{ 2 * padding, 2 * padding });
  result.setDevicePixelRatio(pixelRatio);
  result.fill(Qt::transparent);
  {
    QPainter p(&result);
    const auto logicalPadding = padding / pixelRatio;
    const auto shapeRect = QRectF(QPointF{ logicalPadding, logicalPadding }, QSizeF(deviceSize) / pixelRatio);
    drawNinePatch(&p, shapeRect, ninePatch, pixelRatio);
  }
  return result;
}

void drawRoundedRectDropShadow(
  QPainter* p, QRectF const& rect, double borderRadius, double blurRadius, QColor const& color) {
  if (!p || rect.isEmpty())
    return;

  const auto pixelRatio = p->device() ? p->device()->devicePixelRatioF() : 1.;
  if (!std::isfinite(pixelRatio) || pixelRatio <= 0. || blurRadius * pixelRatio < .5)
    return;

  if (!canUseNinePatch(rect.size(), borderRadius, blurRadius, pixelRatio)) {
    // Too small to be stretched: blur the whole shape.
    const auto shadow =
      getCachedRoundedRectDropShadow(QSize{ qRound(rect.width() * pixelRatio), qRound(rect.height() * pixelRatio) },
        borderRadius, blurRadius, color, pixelRatio);
    const auto shadowSize = shadow.deviceIndependentSize();
    p->drawPixmap(
      QPointF{ rect.center().x() - shadowSize.width() / 2., rect.center().y() - shadowSize.height() / 2. }, shadow);
    return;
  }

  const auto ninePatch = getRoundedRectShadowNinePatch(borderRadius, blurRadius, color, pixelRatio);
  if (!ninePatch.pixmap.isNull()) {
    drawNinePatch(p, rect, ninePatch, pixelRatio);
  }
}

int blurRadiusNecessarySpace(const double blurRadius) {
  return static_cast<int>(std::ceil(blurRadius));
}
} // namespace oclero::qlementine
