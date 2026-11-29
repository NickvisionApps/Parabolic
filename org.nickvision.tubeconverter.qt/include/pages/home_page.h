#ifndef HOMEPAGE_H
#define HOMEPAGE_H

#include <QPaintEvent>
#include <QShowEvent>
#include <QWidget>

namespace Ui
{
    class HomePage;
}

namespace parabolic::qt::pages
{
    class HomePage : public QWidget
    {
        Q_OBJECT

    public:
        HomePage(QWidget* parent = nullptr);
        ~HomePage() override;
        HomePage(const HomePage&) = delete;
        HomePage(HomePage&&) = delete;
        HomePage& operator=(const HomePage&) = delete;
        HomePage& operator=(HomePage&&) = delete;

    Q_SIGNALS:
        void about_requested();
        void add_download_requested();
        void keyring_requested();
        void tag_music_library_requested();

    protected:
        void paintEvent(QPaintEvent* event) override;
        void showEvent(QShowEvent* event) override;

    private:
        Q_SLOT void translate();
        Q_SLOT void whats_new();
        Ui::HomePage* m_ui{ nullptr };
    };
}

#endif
