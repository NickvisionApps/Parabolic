// SPDX-FileCopyrightText: Olivier Cléro <oclero@hotmail.com>
// SPDX-License-Identifier: MIT

#pragma once

#include <QCalendarWidget>
#include <QFont>
#include <QList>
#include <QMap>
#include <QSize>
#include <QTextCharFormat>
#include <Qt>

class QObject;
class QWidget;

namespace oclero::qlementine {
class PolishedWidgetRegistry {
public:
  struct Entry {
    QList<QObject*> eventFilters;
    Qt::FocusPolicy focusPolicy{ Qt::NoFocus };
    QSize minimumSize;
    QSize maximumSize;
    QFont font;
    bool hasExplicitFont{ false };
    bool hover{ false };
    bool opaquePaintEvent{ false };
    bool mouseTracking{ false };
    QCalendarWidget::HorizontalHeaderFormat calendarHeaderFormat{ QCalendarWidget::ShortDayNames };
    QTextCharFormat calendarSaturdayFormat;
    QTextCharFormat calendarSundayFormat;
  };

  Entry& ensure(QWidget* widget);
  const Entry* find(QWidget* widget) const;
  bool hasEventFilters(QWidget* widget) const;

  void addEventFilter(QWidget* widget, Entry& entry, QObject* eventFilter);
  void rememberEventFilter(Entry& entry, QObject* eventFilter);
  void removeAndDeleteEventFilters(QWidget* widget);
  void forgetDestroyedWidget(QWidget* widget, QObject* destructionEventFilter);

private:
  QMap<QWidget*, Entry> _widgets;
};
} // namespace oclero::qlementine
