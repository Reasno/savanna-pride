# Builds raylib (through raylib-sys's CMake build) against the static C runtime on Windows,
# matching the static CRT linked by Cargo. One runtime lives in the executable; no Visual C++
# redistributable is required.
set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded" CACHE STRING "" FORCE)
