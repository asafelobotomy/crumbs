# crumBS's window (crumbs-gui): Qt Quick over the `crumbs` command line. Built apart from the
# Rust workspace; the packages build both. Qt 6.7+ only, no KDE frameworks.
cmake_minimum_required(VERSION 3.21)

# One version for the command and its window: the workspace's.
file(STRINGS "${CMAKE_CURRENT_SOURCE_DIR}/../Cargo.toml" _version_line REGEX "^version = \"[0-9.]+\"" LIMIT_COUNT 1)
string(REGEX REPLACE "^version = \"([0-9.]+)\"" "\\1" CRUMBS_VERSION "${_version_line}")
project(crumbs-gui VERSION ${CRUMBS_VERSION} LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

option(CRUMBS_GUI_TESTS "Build the window's tests" ON)

find_package(Qt6 6.7 REQUIRED COMPONENTS Core Gui Quick QuickControls2 Network)
qt_standard_project_setup(REQUIRES 6.7)

set(PAGE ${CMAKE_CURRENT_SOURCE_DIR}/../uq/pages/crumbs)

# What needs no window: running crumbs, following files, one-window hand-over.
add_library(crumbs_gui_core STATIC
    src/runner.cpp src/runner.h
    src/host.cpp src/host.h
    src/instance.cpp src/instance.h
    src/uqtheme.cpp src/uqtheme.h
    src/uqdiag.cpp src/uqdiag.h
)
target_include_directories(crumbs_gui_core PUBLIC src)
target_compile_definitions(crumbs_gui_core PUBLIC CRUMBS_GUI_VERSION="${PROJECT_VERSION}")
target_link_libraries(crumbs_gui_core PUBLIC Qt6::Core Qt6::Network)

qt_add_executable(crumbs-gui
    src/main.cpp
    src/iconprovider.cpp src/iconprovider.h
    src/uqwheel_quick.cpp src/uqwheel.h
)

# Must be set before the module is defined, or qmldir lists Theme as a plain type.
set_source_files_properties(qml/Theme.qml PROPERTIES QT_QML_SINGLETON_TYPE TRUE)

file(GLOB WINDOW_QML RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS qml/*.qml qml/*.js qml/*.mjs)
file(GLOB WINDOW_ICONS RELATIVE ${CMAKE_CURRENT_SOURCE_DIR} CONFIGURE_DEPENDS icons/*.svg)
qt_add_qml_module(crumbs-gui
    URI Crumbs
    VERSION 1.0
    QML_FILES ${WINDOW_QML}
    RESOURCES ${WINDOW_ICONS}
)

# Three folders of plain files beside the module, read at run time:
# - the Settings page's own sections, logic and command table (uq/pages/crumbs), unchanged, so the
#   window and the page are one piece of code;
# - org.uq.settings: the controls those sections are written against, drawn for this window;
# - CrumbsStyle: the Qt Quick Controls style of every button, field and bar in it.
file(GLOB PAGE_FILES CONFIGURE_DEPENDS ${PAGE}/*.qml ${PAGE}/*.js ${PAGE}/page.toml)
qt_add_resources(crumbs-gui page PREFIX /crumbs/page BASE ${PAGE} FILES ${PAGE_FILES})
qt_add_resources(crumbs-gui own PREFIX /crumbs FILES wizard.toml)
file(GLOB SETTINGS_FILES CONFIGURE_DEPENDS settings/*.qml settings/qmldir)
qt_add_resources(crumbs-gui settings PREFIX /qt/qml/org/uq/settings BASE settings FILES ${SETTINGS_FILES})
file(GLOB STYLE_FILES CONFIGURE_DEPENDS style/*.qml style/qmldir)
qt_add_resources(crumbs-gui style PREFIX /qt/qml/CrumbsStyle BASE style FILES ${STYLE_FILES})

target_link_libraries(crumbs-gui PRIVATE crumbs_gui_core Qt6::Gui Qt6::Quick Qt6::QuickControls2)

include(GNUInstallDirs)
install(TARGETS crumbs-gui RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
install(FILES packaging/io.github.asafelobotomy.crumbs.desktop DESTINATION ${CMAKE_INSTALL_DATADIR}/applications)
install(FILES packaging/io.github.asafelobotomy.crumbs.metainfo.xml DESTINATION ${CMAKE_INSTALL_DATADIR}/metainfo)
install(FILES icons/crumbs.svg DESTINATION ${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps
    RENAME io.github.asafelobotomy.crumbs.svg)

if(CRUMBS_GUI_TESTS)
    enable_testing()
    find_package(Qt6 REQUIRED COMPONENTS Test)
    foreach(t runner instance)
        add_executable(tst_${t} tests/tst_${t}.cpp)
        target_link_libraries(tst_${t} PRIVATE crumbs_gui_core Qt6::Test)
        add_test(NAME ${t} COMMAND tst_${t})
    endforeach()
endif()
