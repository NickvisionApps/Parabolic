#include "user.h"
#include <string>
#ifdef _WIN32
#define SECURITY_WIN32
#include <array>
#include <lm.h>
#include <security.h>
#include <windows.h>
#include "string_manip.h"
#else
#include <cerrno>
#include <pwd.h>
#include <unistd.h>
#include <vector>
#endif

namespace parabolic::user
{
    std::string full_name()
    {
#ifdef _WIN32
        std::array<wchar_t, 257> username_buffer{};
        DWORD username_length{ static_cast<DWORD>(username_buffer.size()) };
        std::string username;
        if (GetUserNameW(username_buffer.data(), &username_length) != 0 && username_length > 0)
        {
            username = string_manip::str(std::wstring{ username_buffer.data(), username_length - 1 });
        }
        std::array<wchar_t, 1024> display_buffer{};
        ULONG display_length{ static_cast<ULONG>(display_buffer.size()) };
        std::string name;
        if (GetUserNameExW(NameDisplay, display_buffer.data(), &display_length) != 0 && display_length > 0)
        {
            name = string_manip::str(std::wstring{ display_buffer.data(), display_length });
        }
        if (name.empty())
        {
            LPBYTE info{ nullptr };
            if (NetUserGetInfo(nullptr, string_manip::wstr(username).c_str(), 10, &info) == NERR_Success)
            {
                const USER_INFO_10* user_info{ reinterpret_cast<const USER_INFO_10*>(info) };
                if (user_info->usri10_full_name != nullptr)
                {
                    name = string_manip::str(user_info->usri10_full_name);
                }
                NetApiBufferFree(info);
            }
        }
        return name.empty() ? username : name;
#else
        passwd entry{};
        passwd* result{ nullptr };
        std::vector<char> buffer(1024);
        int status{ 0 };
        while ((status = getpwuid_r(geteuid(), &entry, buffer.data(), buffer.size(), &result)) == ERANGE)
        {
            buffer.resize(buffer.size() * 2);
        }
        if (status != 0 || result == nullptr)
        {
            return {};
        }
        const std::string gecos{ entry.pw_gecos != nullptr ? entry.pw_gecos : "" };
        const std::string name{ gecos.substr(0, gecos.find(',')) };
        return name.empty() ? std::string{ entry.pw_name } : name;
#endif
    }
}
