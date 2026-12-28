# Unreleased
- updated the bundled liblsl from 1.16.2 to 1.17.7 (now requires CMake 3.23 and a C++17 compiler)
- fixed linking on Linux distributions that install libraries into `lib64`
- fixed compilation on platforms where C `char` is unsigned (e.g., Linux on ARM)
- `i64` samples can now be sent and received on Windows
- `StreamOutlet`, `StreamInlet` and `ContinuousResolver` are now `Send`
- pushing an empty chunk with separate time stamps is now a no-op instead of a panic

# 0.1.1
- transferred repo from https://github.com/intheon to https://github.com/labstreaminglayer organization and updated links

# 0.1.0
- Initial Release