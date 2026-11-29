#include "application.h"
#include <ctime>
#include <curl/curl.h>
#include <format>
#include <memory>
#include <random>
#include <semver.hpp>
#include <string>
#include <vector>
#include "configuration.h"
#include "discovery.h"
#include "download.h"
#include "history.h"
#include "keyring.h"
#include "translation.h"
#include "update.h"
#include "user.h"

namespace parabolic::application
{
    const std::string& Product::id() const
    {
        return m_id;
    }

    void Product::set_id(const std::string& id)
    {
        m_id = id;
    }

    const std::string& Product::name() const
    {
        return m_name;
    }

    void Product::set_name(const std::string& name)
    {
        m_name = name;
    }

    const std::string& Product::short_name() const
    {
        return m_short_name;
    }

    void Product::set_short_name(const std::string& short_name)
    {
        m_short_name = short_name;
    }

    const std::string& Product::repo_owner() const
    {
        return m_repo_owner;
    }

    void Product::set_repo_owner(const std::string& repo_owner)
    {
        m_repo_owner = repo_owner;
    }

    const std::string& Product::repo_name() const
    {
        return m_repo_name;
    }

    void Product::set_repo_name(const std::string& repo_name)
    {
        m_repo_name = repo_name;
    }

    const std::string& Product::description() const
    {
        return m_description;
    }

    void Product::set_description(const std::string& description)
    {
        m_description = description;
    }

    const semver::version<>& Product::version() const
    {
        return m_version;
    }

    void Product::set_version(const semver::version<>& version)
    {
        m_version = version;
    }

    const std::string& Product::changelog() const
    {
        return m_changelog;
    }

    void Product::set_changelog(const std::string& changelog)
    {
        m_changelog = changelog;
    }

    const std::string& Product::repo_url() const
    {
        if (m_repo_url.empty())
        {
            m_repo_url = std::format("https://github.com/{}/{}", m_repo_owner, m_repo_name);
        }
        return m_repo_url;
    }

    const std::string& Product::issues_url() const
    {
        if (m_issues_url.empty())
        {
            m_issues_url = std::format("https://github.com/{}/{}/issues", m_repo_owner, m_repo_name);
        }
        return m_issues_url;
    }

    const std::string& Product::discussions_url() const
    {
        if (m_discussions_url.empty())
        {
            m_discussions_url = std::format("https://github.com/{}/{}/discussions", m_repo_owner, m_repo_name);
        }
        return m_discussions_url;
    }

    State::State()
    {
        curl_global_init(CURL_GLOBAL_ALL);
        m_product = std::make_unique<Product>();
        m_product->set_id("org.nickvision.tubeconverter");
        m_product->set_name("Nickvision Parabolic");
        m_product->set_short_name("Parabolic");
        m_product->set_repo_owner("NickvisionApps");
        m_product->set_repo_name("Parabolic");
        m_product->set_description("Download web video and audio");
        m_product->set_version(semver::from_string("2026.11.0-next"));
        m_product->set_changelog(R"(- Rewrote Parabolic from C# to C++ and Qt6
- Improved the storage of credentials directly to the system's keyring
- Fixed an issue where cropping audio thumbnails failed)");
        m_configuration = std::make_unique<configuration::Configuration>(m_product->name());
        m_translator = std::make_unique<translation::Translator>(m_product->short_name());
        m_discovery = std::make_unique<discovery::Manager>();
        m_downloads = std::make_unique<download::Manager>();
        m_history = std::make_unique<history::Store>(m_product->name());
        m_keyring = std::make_unique<keyring::Store>(m_product->id());
#ifdef _WIN32
#ifdef _M_ARM64
        m_updater = std::make_unique<update::Updater>(m_product->repo_owner(),
                                                      m_product->repo_name(),
                                                      m_product->version(),
                                                      "NickvisionParabolicSetup-arm64.exe");
#else
        m_updater = std::make_unique<update::Updater>(m_product->repo_owner(),
                                                      m_product->repo_name(),
                                                      m_product->version(),
                                                      "NickvisionParabolicSetup-x64.exe");
#endif
#elifdef __APPLE__
#ifdef __aarch64__
        m_updater = std::make_unique<update::Updater>(m_product->repo_owner(),
                                                      m_product->repo_name(),
                                                      m_product->version(),
                                                      "NickvisionParabolic-arm64.dmg");
#else
        m_updater = std::make_unique<update::Updater>(m_product->repo_owner(),
                                                      m_product->repo_name(),
                                                      m_product->version(),
                                                      "NickvisionParabolic-x64.dmg");
#endif
#elifdef __linux__
#ifdef __aarch64__
        m_updater = std::make_unique<update::Updater>(m_product->repo_owner(),
                                                      m_product->repo_name(),
                                                      m_product->version(),
                                                      "NickvisionParabolic-arm64.AppImage");
#else
        m_updater = std::make_unique<update::Updater>(m_product->repo_owner(),
                                                      m_product->repo_name(),
                                                      m_product->version(),
                                                      "NickvisionParabolic-x64.AppImage");
#endif
#endif
    }

    State::~State()
    {
        m_configuration.reset();
        m_discovery.reset();
        m_downloads.reset();
        m_history.reset();
        m_keyring.reset();
        m_product.reset();
        m_translator.reset();
        m_updater.reset();
        curl_global_cleanup();
    }

    State& State::instance()
    {
        static State instance;
        return instance;
    }

    configuration::Configuration& State::configuration() const
    {
        return *m_configuration;
    }

    discovery::Manager& State::discovery() const
    {
        m_discovery->set_options(m_configuration->discovery_options(), m_configuration->extractor_options());
        return *m_discovery;
    }

    download::Manager& State::downloads() const
    {
        m_downloads->set_options(m_configuration->download_options());
        return *m_downloads;
    }

    std::string State::greeting() const
    {
        std::time_t now{ std::time(nullptr) };
        std::tm local{};
#ifdef _WIN32
        localtime_s(&local, &now);
#else
        localtime_r(&now, &local);
#endif
        std::string name{ user::full_name() };
        if (local.tm_hour < 6)
        {
            return m_translator->_p("Night", "Good Morning, {}!", name.substr(0, name.find(' ')));
        }
        if (local.tm_hour < 12)
        {
            return m_translator->_p("Morning", "Good Morning, {}!", name.substr(0, name.find(' ')));
        }
        if (local.tm_hour < 18)
        {
            return m_translator->_("Good Afternoon, {}!", name.substr(0, name.find(' ')));
        }
        return m_translator->_("Good Evening, {}!", name.substr(0, name.find(' ')));
    }

    history::Store& State::history() const
    {
        m_history->set_options(m_configuration->history_options());
        return *m_history;
    }

    keyring::Store& State::keyring() const
    {
        return *m_keyring;
    }

    const Product& State::product() const
    {
        return *m_product;
    }

    std::string State::tip() const
    {
        static std::mt19937 generator{ std::random_device{}() };
        std::vector<std::string> tips{
            m_translator->_("Paste a playlist link in the Add Download dialog to set up every video in it at once."),
            m_translator->_("Add a batch file in the Add Download dialog to set up downloads for every link in it at once."),
            m_translator->_("Some sites need you to be signed in. In Settings, under Extractor, choose a file (or browser) for "
                            "Parabolic to borrow cookies from."),
            m_translator->_("Choose preferred codecs in Settings, under Discovery, to narrow the formats shown when adding a "
                            "download."),
            m_translator->_("Parabolic tells real subtitles from auto-generated ones. Choose which to show in Settings, under "
                            "Discovery."),
            m_translator->_(
                    "Turn on SponsorBlock in Settings, under Extractor, to cut sponsored segments out of YouTube videos."),
            m_translator->_("Limit download speed in Settings, under Extractor, so Parabolic doesn't use all your bandwidth."),
            m_translator->_(
                    "If downloads feel slow, try aria2 in Settings, under Downloads. It can be faster in some regions."),
            m_translator->_(
                    "Parabolic can keep your computer awake during downloads. Turn it on in Settings, under Downloads."),
            m_translator->_("Embed thumbnails and metadata so your downloads look right in any media player. Find both in "
                            "Settings, under Extractor."),
            m_translator->_("Crop audio thumbnails to squares in Settings, under Extractor, so cover art looks right in music "
                            "players."),
            m_translator->_("Turn on Remove Source Data in Settings, under Extractor, to clear metadata that identifies where "
                            "a file came from."),
            m_translator->_("Parabolic can translate embedded titles and chapters into your language. Turn it on in Settings, "
                            "under Extractor."),
            m_translator->_("Choose how long Parabolic keeps your download history in Settings, or set it to Never."),
            m_translator->_(
                    "Save your own yt-dlp postprocessing arguments in Settings, then pick them when you add a download."),
            m_translator->_("Save website logins in the Keyring so Parabolic can download videos that need an account."),
        };
        std::uniform_int_distribution<std::size_t> distribution{ 0, tips.size() - 1 };
        return m_translator->_("**Tip:** {}", tips[distribution(generator)]);
    }

    const translation::Translator& State::translator() const
    {
        translation::Options options{ m_configuration->translation_options() };
        m_translator->set_options(options);
        if (options.language() != translation::Translator::follow_system_language() &&
            options.language() != m_translator->language())
        {
            options.set_language(m_translator->language());
            m_configuration->set_translation_options(options);
        }
        return *m_translator;
    }

    const update::Updater& State::updater() const
    {
        m_updater->set_options(m_configuration->update_options());
        return *m_updater;
    }
}
