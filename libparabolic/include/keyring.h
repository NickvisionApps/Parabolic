#ifndef KEYRING_H
#define KEYRING_H

#include <SQLiteCpp/SQLiteCpp.h>
#include <chrono>
#include <expected>
#include <mutex>
#include <nlohmann/json.hpp>
#include <string>
#include <string_view>
#include <vector>

namespace parabolic::keyring
{
    class Credential
    {
    public:
        Credential() = default;
        Credential(std::string name, std::string url, std::string username, std::string password);
        [[nodiscard]] const std::string& name() const;
        void set_name(const std::string& name);
        [[nodiscard]] const std::string& url() const;
        void set_url(const std::string& url);
        [[nodiscard]] const std::string& username() const;
        void set_username(const std::string& username);
        [[nodiscard]] const std::string& password() const;
        void set_password(const std::string& password);
        [[nodiscard]] const std::string& icon() const;
        void set_icon(const std::string& icon);
        [[nodiscard]] const std::string& note() const;
        void set_note(const std::string& note);
        [[nodiscard]] const std::chrono::system_clock::time_point& created_on() const;
        void set_created_on(const std::chrono::system_clock::time_point& created_on);
        [[nodiscard]] const std::chrono::system_clock::time_point& modified_on() const;
        void set_modified_on(const std::chrono::system_clock::time_point& modified_on);
        std::strong_ordering operator<=>(const Credential& rhs) const;
        bool operator==(const Credential& rhs) const;
        friend void from_json(const nlohmann::json& json, Credential& credential);
        friend void to_json(nlohmann::json& json, const Credential& credential);

    private:
        std::string m_name;
        std::string m_url;
        std::string m_username;
        std::string m_password;
        std::string m_icon;
        std::string m_note;
        std::chrono::system_clock::time_point m_created_on{ std::chrono::system_clock::now() };
        std::chrono::system_clock::time_point m_modified_on{ std::chrono::system_clock::now() };
    };

    class Store
    {
    public:
        Store(std::string_view app_id, std::string_view app_name);
        [[nodiscard]] std::expected<void, std::string> add(const Credential& credential);
        [[nodiscard]] std::expected<Credential, std::string> get(const std::string& name) const;
        [[nodiscard]] std::vector<Credential> get_all() const;
        [[nodiscard]] std::expected<void, std::string> remove(const std::string& name);
        [[nodiscard]] std::expected<void, std::string> update(const Credential& credential);

    private:
        mutable std::mutex m_mutex;
        SQLite::Database m_database;
        std::string m_app_id;
    };
}

#endif
