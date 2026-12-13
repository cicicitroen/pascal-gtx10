#pragma once

// Initialized once at proxy startup. Keep tools, flags, logs and pak precache local.
// No trailing separator: a backslash before a closing command-line quote escapes it.
static std::wstring g_meshDump, g_meshCache;

static std::wstring MeshDirectory(const wchar_t *variable, const wchar_t *leaf) {
    auto fallback = g_dir + leaf;
    wchar_t value[MAX_PATH];
    DWORD count = GetEnvironmentVariableW(variable, value, MAX_PATH);
    if (count && count < MAX_PATH) {
        std::wstring path(value, count);
        std::replace(path.begin(), path.end(), L'/', L'\\');
        while (!path.empty() && path.back() == L'\\')
            path.pop_back();
        if (path.size() > 3 && path[1] == L':' && path[2] == L'\\' &&
            path.find(L'"') == std::wstring::npos) {
            CreateDirectoryW(path.c_str(), nullptr);
            DWORD attrs = GetFileAttributesW(path.c_str());
            if (attrs != INVALID_FILE_ATTRIBUTES && (attrs & FILE_ATTRIBUTE_DIRECTORY))
                return path;
        }
    }
    if (count)
        Log("Invalid or unavailable %ls, using %ls", variable, fallback.c_str());
    CreateDirectoryW(fallback.c_str(), nullptr);
    return fallback;
}

static void InitMeshPaths() {
    g_meshDump = MeshDirectory(L"MESHEMU_DUMP_DIR", L"dump");
    g_meshCache = MeshDirectory(L"MESHEMU_CACHE_DIR", L"cache");
    Log("mesh paths: dump=%ls cache=%ls", g_meshDump.c_str(), g_meshCache.c_str());
}
