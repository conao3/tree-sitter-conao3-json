cmake_minimum_required(VERSION 3.13)

project(tree-sitter-conao3_json
        VERSION "0.1.0"
        DESCRIPTION "json parser"
        HOMEPAGE_URL "https://github.com/conao3/tree-sitter-conao3-json"
        LANGUAGES C)

option(BUILD_SHARED_LIBS "Build using shared libraries" ON)
option(TREE_SITTER_REUSE_ALLOCATOR "Reuse the library allocator" OFF)

set(PARSER_SOURCE "${CMAKE_CURRENT_SOURCE_DIR}/src/parser.c")
file(STRINGS "${PARSER_SOURCE}" PARSER_ABI_LINE REGEX "^#define LANGUAGE_VERSION [0-9]+$")
string(REGEX REPLACE "^#define LANGUAGE_VERSION " "" PARSER_ABI "${PARSER_ABI_LINE}")
set(TREE_SITTER_ABI_VERSION "${PARSER_ABI}" CACHE STRING "Tree-sitter ABI version")
if(NOT "${TREE_SITTER_ABI_VERSION}" MATCHES "^[0-9]+$")
    unset(TREE_SITTER_ABI_VERSION CACHE)
    message(FATAL_ERROR "TREE_SITTER_ABI_VERSION must be an integer")
endif()

find_program(TREE_SITTER_CLI tree-sitter DOC "Tree-sitter CLI")

# Use the checked-in parser by default. An ABI override generates a separate
# parser in the build directory and never modifies the checked-in C source.
if(NOT TREE_SITTER_ABI_VERSION STREQUAL PARSER_ABI)
    if(NOT TREE_SITTER_CLI)
        message(FATAL_ERROR "A Tree-sitter CLI is required to generate an alternate parser ABI")
    endif()
    set(PARSER_DIR "${CMAKE_CURRENT_BINARY_DIR}/abi-${TREE_SITTER_ABI_VERSION}")
    set(PARSER_SOURCE "${PARSER_DIR}/parser.c")
    add_custom_command(OUTPUT "${PARSER_SOURCE}"
                       DEPENDS src/grammar.json tree-sitter.json
                       COMMAND "${CMAKE_COMMAND}" -E make_directory "${PARSER_DIR}"
                       COMMAND "${TREE_SITTER_CLI}" generate src/grammar.json
                                --abi=${TREE_SITTER_ABI_VERSION} --output "${PARSER_DIR}"
                       WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
                       COMMENT "Generating parser for ABI ${TREE_SITTER_ABI_VERSION}"
                       VERBATIM)
endif()

add_library(tree-sitter-conao3_json "${PARSER_SOURCE}")
if(EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/src/scanner.c)
  target_sources(tree-sitter-conao3_json PRIVATE src/scanner.c)
endif()
target_include_directories(tree-sitter-conao3_json PRIVATE src)

target_compile_definitions(tree-sitter-conao3_json PRIVATE
                           $<$<BOOL:${TREE_SITTER_REUSE_ALLOCATOR}>:TREE_SITTER_REUSE_ALLOCATOR>
                           $<$<CONFIG:Debug>:TREE_SITTER_DEBUG>)

set_target_properties(tree-sitter-conao3_json
                      PROPERTIES
                      C_STANDARD 11
                      POSITION_INDEPENDENT_CODE ON
                      SOVERSION "${TREE_SITTER_ABI_VERSION}.${PROJECT_VERSION_MAJOR}"
                      DEFINE_SYMBOL "")

include(GNUInstallDirs)

configure_file(bindings/c/tree-sitter-conao3_json.pc.in
               "${CMAKE_CURRENT_BINARY_DIR}/tree-sitter-conao3_json.pc" @ONLY)

install(FILES bindings/c/tree-sitter-conao3_json.h
        DESTINATION "${CMAKE_INSTALL_INCLUDEDIR}/tree_sitter")
install(FILES "${CMAKE_CURRENT_BINARY_DIR}/tree-sitter-conao3_json.pc"
        DESTINATION "${CMAKE_INSTALL_DATAROOTDIR}/pkgconfig")
install(TARGETS tree-sitter-conao3_json
        LIBRARY DESTINATION "${CMAKE_INSTALL_LIBDIR}")

add_custom_target(ts-test "${TREE_SITTER_CLI}" test
                  WORKING_DIRECTORY "${CMAKE_CURRENT_SOURCE_DIR}"
                  COMMENT "tree-sitter test")
