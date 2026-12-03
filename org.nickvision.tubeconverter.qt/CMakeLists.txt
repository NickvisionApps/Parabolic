qt_standard_project_setup()

qt_add_executable("${PROJECT_NAME}.qt" WIN32 MACOSX_BUNDLE
    "include/app.h"
    "include/controls/empty_state.h"
    "include/controls/icon_selector.h"
    "include/controls/keyring_credential_dialog.h"
    "include/controls/postprocessing_argument_dialog.h"
    "include/helpers/translation_notifier.h"
    "include/pages/downloads_page.h"
    "include/pages/history_page.h"
    "include/pages/home_page.h"
    "include/pages/keyring_page.h"
    "include/views/main_window.h"
    "include/views/settings_dialog.h"
    "include/views/splash_screen.h"
    "src/app.cpp"
    "src/controls/empty_state.cpp"
    "src/controls/icon_selector.cpp"
    "src/controls/keyring_credential_dialog.cpp"
    "src/controls/keyring_credential_dialog.ui"
    "src/controls/postprocessing_argument_dialog.cpp"
    "src/controls/postprocessing_argument_dialog.ui"
    "src/helpers/translation_notifier.cpp"
    "src/main.cpp"
    "src/pages/downloads_page.cpp"
    "src/pages/downloads_page.ui"
    "src/pages/history_page.cpp"
    "src/pages/history_page.ui"
    "src/pages/home_page.cpp"
    "src/pages/home_page.ui"
    "src/pages/keyring_page.cpp"
    "src/pages/keyring_page.ui"
    "src/views/main_window.cpp"
    "src/views/main_window.ui"
    "src/views/settings_dialog.cpp"
    "src/views/settings_dialog.ui"
    "src/views/splash_screen.cpp"
    "src/views/splash_screen.ui")
qt_add_resources("${PROJECT_NAME}.qt" "resources"
    PREFIX "/"
    BASE "${CMAKE_SOURCE_DIR}/resources"
    FILES "${CMAKE_SOURCE_DIR}/resources/org.nickvision.tubeconverter.svg")
target_include_directories("${PROJECT_NAME}.qt" PRIVATE "include")
set_target_properties("${PROJECT_NAME}.qt" PROPERTIES OUTPUT_NAME "${DISPLAY_NAME}")
if (WIN32)
    target_compile_options("${PROJECT_NAME}.qt" PRIVATE /W4)
else ()
    target_compile_options("${PROJECT_NAME}.qt" PRIVATE -Wall -Wextra -Wpedantic)
endif ()

if (APPLE)
    set_target_properties("${PROJECT_NAME}.qt" PROPERTIES
        MACOSX_BUNDLE_GUI_IDENTIFIER "${PROJECT_NAME}"
        MACOSX_BUNDLE_BUNDLE_NAME "${DISPLAY_NAME}"
        MACOSX_BUNDLE_BUNDLE_VERSION "${PROJECT_VERSION}"
        MACOSX_BUNDLE_SHORT_VERSION_STRING "${PROJECT_VERSION}"
        MACOSX_BUNDLE_COPYRIGHT "Copyright (c) 2021-2026 Nickvision"
        MACOSX_BUNDLE_ICON_FILE "${PROJECT_NAME}.icns")
    include(MacosHelpers)
    generate_app_icon("${PROJECT_NAME}.qt" "${CMAKE_SOURCE_DIR}/resources/${PROJECT_NAME}.png")
endif ()

find_package(ICU REQUIRED COMPONENTS uc)
target_link_libraries("${PROJECT_NAME}.qt" PRIVATE "lib${SHORT_NAME}" ICU::uc qlementine qlementine-icons)

add_dependencies("${PROJECT_NAME}.qt" "${SHORT_NAME}_translations")
add_custom_command(TARGET "${PROJECT_NAME}.qt" POST_BUILD
    COMMAND "${CMAKE_COMMAND}" -E copy_directory "${CMAKE_BINARY_DIR}/locale" "$<TARGET_FILE_DIR:${PROJECT_NAME}.qt>/locale"
    COMMENT "Copying translations"
    VERBATIM)
