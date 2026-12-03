// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#pragma once

#include <oclero/qlementine/qlementine_export.h>
#include <oclero/qlementine/widgets/PopoverButton.hpp>

class QLineEdit;
class QListWidget;

namespace oclero::qlementine {
/// A button that shows the selected icon and opens a Popover with a searchable grid of the SVG icons
/// found in a directory. The selected icon is stored as its resource path.
class QLEMENTINE_EXPORT IconSelector : public PopoverButton {
  Q_OBJECT

  Q_PROPERTY(QString iconPath READ iconPath WRITE setIconPath NOTIFY iconPathChanged)
  Q_PROPERTY(QString iconDirectory READ iconDirectory WRITE setIconDirectory NOTIFY iconDirectoryChanged)
  Q_PROPERTY(QString searchPlaceholderText READ searchPlaceholderText WRITE setSearchPlaceholderText NOTIFY
      searchPlaceholderTextChanged)

public:
  explicit IconSelector(QWidget* parent = nullptr);
  ~IconSelector() override = default;

  /// Resource path of the selected icon, rendered at iconSize(). Empty means no icon is selected.
  const QString& iconPath() const;
  Q_SLOT void setIconPath(const QString& iconPath);

  /// Directory searched recursively for SVG icons. Defaults to the 16px qlementine-icons directory.
  const QString& iconDirectory() const;
  Q_SLOT void setIconDirectory(const QString& iconDirectory);

  /// Placeholder text of the search field. Defaults to "Search...".
  QString searchPlaceholderText() const;
  Q_SLOT void setSearchPlaceholderText(const QString& text);

  QSize sizeHint() const override;

Q_SIGNALS:
  void iconPathChanged(const QString& iconPath);
  void iconDirectoryChanged();
  void searchPlaceholderTextChanged();

private:
  QString _iconPath;
  QString _iconDirectory{ QStringLiteral(":/qlementine/icons/16") };
  QLineEdit* _searchLineEdit{ nullptr };
  QListWidget* _listWidget{ nullptr };
};
} // namespace oclero::qlementine
