# The release bundles JsonCpp as an ExternalProject. Build the three library
# sources directly so the legacy build needs neither a downloader nor ccache.
set(JSONCPP_INCLUDE_DIR "${PORT_JSONCPP}/include")
add_library(jsoncpp STATIC
	"${PORT_JSONCPP}/src/lib_json/json_reader.cpp"
	"${PORT_JSONCPP}/src/lib_json/json_value.cpp"
	"${PORT_JSONCPP}/src/lib_json/json_writer.cpp")
target_include_directories(jsoncpp PUBLIC "${JSONCPP_INCLUDE_DIR}")
target_compile_definitions(jsoncpp PRIVATE JSON_USE_INT64_DOUBLE_CONVERSION)
