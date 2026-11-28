#ifndef SPLASHSCREEN_H
#define SPLASHSCREEN_H

#include <QPaintEvent>
#include <QWidget>

namespace Ui
{
    class SplashScreen;
}

namespace parabolic::qt::views
{
    class SplashScreen : public QWidget
    {
        Q_OBJECT

    public:
        SplashScreen(QWidget* parent = nullptr);
        ~SplashScreen() override;
        SplashScreen(const SplashScreen&) = delete;
        SplashScreen(SplashScreen&&) = delete;
        void run();
        SplashScreen& operator=(const SplashScreen&) = delete;
        SplashScreen& operator=(SplashScreen&&) = delete;

    protected:
        void paintEvent(QPaintEvent* event) override;

    private:
        Ui::SplashScreen* m_ui{ nullptr };
    };
}

#endif
