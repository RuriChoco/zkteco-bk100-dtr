#pragma once

#include "rust/cxx.h"
#include <cstdint>

namespace bk100 {

std::int32_t run_qt_app(rust::Str initial_folder);
std::int32_t verify_qt_ui(rust::Str initial_folder, rust::Str out_dir);

} // namespace bk100
