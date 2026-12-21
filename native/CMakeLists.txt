cmake_minimum_required(VERSION 3.21)
project(qt_bridge LANGUAGES CXX)

find_package(Qt6 REQUIRED COMPONENTS Widgets)
add_library(qt_bridge STATIC qt_bridge.cpp)
target_compile_features(qt_bridge PRIVATE cxx_std_17)
target_link_libraries(qt_bridge PRIVATE Qt6::Widgets)
set_target_properties(qt_bridge PROPERTIES
    ARCHIVE_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/$<0:>")
file(GENERATE OUTPUT "${CMAKE_BINARY_DIR}/qt-link-dir.txt"
    CONTENT "$<TARGET_LINKER_FILE_DIR:Qt6::Core>")
