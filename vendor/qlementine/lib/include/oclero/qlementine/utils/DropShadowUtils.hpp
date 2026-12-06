// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#pragma once

#include <oclero/qlementine/qlementine_export.h>

#include <QPixmap>
#include <QColor>
#include <QSize>
#include <QRectF>

class QPainter;

namespace oclero::qlementine {
/// Gets a drop shadow for the input pixmap (i.e. a blurred colorized version).
QLEMENTINE_EXPORT QPixmap getDropShadowPixmap(QPixmap const& input, double blurRadius, QColor const& color = Qt::black);

/// Gets a drop shadow for a rounded rectangle of the given size (in logical pixels), with a pixel ratio of 1.
/// The result has padding around the rectangle for the blur.
QLEMENTINE_EXPORT QPixmap getDropShadowPixmap(
  QSize const& size, double borderRadius, double blurRadius, QColor const& color = Qt::black);

/// Gets a drop shadow for a rounded rectangle of the given size (in logical pixels), for the given pixel ratio.
/// The result has padding around the rectangle for the blur.
QLEMENTINE_EXPORT QPixmap getDropShadowPixmap(
  QSize const& size, double borderRadius, double blurRadius, QColor const& color, double pixelRatio);

/// Draws the drop shadow of a rounded rectangle (in logical pixels); the shadow overflows rect because of the blur.
/// Only the corners are blurred and cached (9-patch), so the cost does not depend on the rectangle size.
/// The painter's composition mode is used as is.
QLEMENTINE_EXPORT void drawRoundedRectDropShadow(
  QPainter* p, QRectF const& rect, double borderRadius, double blurRadius, QColor const& color = Qt::black);

/// Calculates the necessary space for a blurred image.
QLEMENTINE_EXPORT int blurRadiusNecessarySpace(const double blurRadius);
} // namespace oclero::qlementine
