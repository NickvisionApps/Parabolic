// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#pragma once

#include <oclero/qlementine/qlementine_export.h>

#include <QIcon>
#include <QWidget>

class QVBoxLayout;

namespace oclero::qlementine {
class IconWidget;
class Label;

/// A placeholder shown when there is no content to display, with an icon, a title and a description,
/// centered vertically. Each element is hidden while empty. Child widgets added to it, such as buttons,
/// are placed under the description, centered horizontally.
class QLEMENTINE_EXPORT EmptyState : public QWidget {
  Q_OBJECT

  Q_PROPERTY(QIcon icon READ icon WRITE setIcon NOTIFY iconChanged)
  Q_PROPERTY(QSize iconSize READ iconSize WRITE setIconSize NOTIFY iconSizeChanged)
  Q_PROPERTY(QString title READ title WRITE setTitle NOTIFY titleChanged)
  Q_PROPERTY(QString description READ description WRITE setDescription NOTIFY descriptionChanged)

public:
  explicit EmptyState(QWidget* parent = nullptr);
  ~EmptyState() override = default;

  /// Icon shown above the title. A null icon hides it.
  const QIcon& icon() const;
  Q_SLOT void setIcon(const QIcon& icon);

  /// Size of the icon. Defaults to 48x48.
  const QSize& iconSize() const;
  Q_SLOT void setIconSize(const QSize& iconSize);

  /// Title, shown with the H4 text role. An empty title hides it.
  QString title() const;
  Q_SLOT void setTitle(const QString& title);

  /// Description, shown under the title with the Subtitle text role and word wrap. An empty description hides it.
  QString description() const;
  Q_SLOT void setDescription(const QString& description);

Q_SIGNALS:
  void iconChanged();
  void iconSizeChanged();
  void titleChanged();
  void descriptionChanged();

protected:
  void childEvent(QChildEvent* evt) override;

private:
  QVBoxLayout* _layout{ nullptr };
  IconWidget* _iconWidget{ nullptr };
  Label* _titleLabel{ nullptr };
  Label* _descriptionLabel{ nullptr };
};
} // namespace oclero::qlementine
