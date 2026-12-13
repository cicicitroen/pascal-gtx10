// Included by proxy.cpp after the legacy converter. All pipe operations run off the caller.
namespace incremental {
static int setting(const char *name, int def, int lo, int hi) {
    const char *v = getenv(name);
    if (!v || !*v)
        return def;
    char *end;
    long n = strtol(v, &end, 10);
    return *end ? def : int(std::clamp<long>(n, lo, hi));
}

static bool enabled() {
    static const bool on = setting("MESHEMU_INCREMENTAL", 0, 0, 1) && HaveConvExe();
    return on;
}

struct Request {
    std::string key;
    ULONGLONG time;
};

struct Queue {
    std::mutex mu;
    std::condition_variable cv;
    std::deque<Request> pending;
    std::unordered_set<std::string> active;
    unsigned peak = 0, added = 0;
    std::atomic<unsigned> duplicates{0};
    std::atomic<unsigned long long> lockUs{0}, lockMax{0}, attempts{0};
    std::atomic<unsigned long long> drawUs{0}, drawMax{0};
    const bool stats = setting("MESHEMU_STATS", 1, 0, 1) != 0;
    const unsigned delay = setting("MESHEMU_BATCH_DELAY_MS", 350, 0, 2000);
    const unsigned limit = setting("MESHEMU_BATCH_SIZE", 32, 1, 256);
};

// The DLL has process lifetime, as do its detached builders.
static Queue &queue() {
    static Queue *q = new Queue;
    return *q;
}

static void submit(std::string key, bool added = false) {
    auto &q = queue();
    {
        std::lock_guard<std::mutex> lock(q.mu);
        if (added)
            ++q.added;
        if (!q.active.insert(key).second) {
            ++q.duplicates;
            return;
        }
        q.pending.push_back({std::move(key), GetTickCount64()});
        q.peak = (std::max)(q.peak, unsigned(q.pending.size()));
    }
    q.cv.notify_one();
}

struct Process {
    HANDLE process = nullptr, input = nullptr, output = nullptr;
    unsigned starts = 0, ok = 0, failures = 0, hits = 0;
    ULONGLONG cpu = 0, reads = 0, writes = 0;

    void sample(bool final) {
        FILETIME start{}, end{}, kernel{}, user{};
        IO_COUNTERS io{};
        if (!process)
            return;
        GetProcessTimes(process, &start, &end, &kernel, &user);
        GetProcessIoCounters(process, &io);
        auto ticks = [](FILETIME t) { return (ULONGLONG(t.dwHighDateTime) << 32) | t.dwLowDateTime; };
        auto total = cpu + ticks(kernel) + ticks(user);
        if (final) {
            cpu = total;
            reads += io.ReadTransferCount;
            writes += io.WriteTransferCount;
        } else {
            Log("mesh worker: starts=%u ok=%u failed=%u hits=%u hit_pct=%.2f cpu_ms=%.1f read_B=%llu write_B=%llu",
                starts, ok, failures, hits, 100.0 * hits / (std::max)(1u, hits + ok + failures), total / 10000.0,
                reads + io.ReadTransferCount, writes + io.WriteTransferCount);
        }
    }

    void close() {
        if (input)
            CloseHandle(input);
        if (output)
            CloseHandle(output);
        if (process) {
            WaitForSingleObject(process, INFINITE);
            sample(true);
            CloseHandle(process);
        }
        input = output = process = nullptr;
    }

    bool ack() {
        char line[96]{};
        DWORD n;
        for (unsigned i = 0; i + 1 < sizeof(line); ++i) {
            if (!ReadFile(output, line + i, 1, &n, nullptr) || !n)
                return false;
            if (line[i] != '\n')
                continue;
            unsigned a, b, c;
            if (sscanf(line, "%u %u %u", &a, &b, &c) != 3)
                return false;
            ok += a;
            failures += b;
            hits += c;
            return true;
        }
        return false;
    }

    bool start() {
        SECURITY_ATTRIBUTES sa{sizeof(sa), nullptr, TRUE};
        HANDLE in = nullptr, out = nullptr;
        HANDLE log =
            CreateFileW((g_dir + L"convert.log").c_str(), FILE_APPEND_DATA, FILE_SHARE_READ | FILE_SHARE_WRITE,
                        &sa, OPEN_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
        if (log == INVALID_HANDLE_VALUE)
            return false;
        if (CreatePipe(&in, &input, &sa, 0) && SetHandleInformation(input, HANDLE_FLAG_INHERIT, 0) &&
            CreatePipe(&output, &out, &sa, 0) && SetHandleInformation(output, HANDLE_FLAG_INHERIT, 0)) {
            STARTUPINFOEXW si{};
            si.StartupInfo.cb = sizeof(si);
            si.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
            si.StartupInfo.hStdInput = in;
            si.StartupInfo.hStdOutput = out;
            si.StartupInfo.hStdError = log;
            PROCESS_INFORMATION pi{};
            auto tools = g_dir + L"tools\\";
            auto cmd = L"\"" + tools + L"meshemu-conv.exe\" serve \"" + g_meshDump + L"\" \"" + g_meshCache + L"\"";
            // Do not keep unrelated game handles alive for the entire session.
            SIZE_T size = 0;
            InitializeProcThreadAttributeList(nullptr, 1, 0, &size);
            std::vector<char> storage(size);
            si.lpAttributeList = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(storage.data());
            HANDLE streams[] = {in, out, log};
            if (InitializeProcThreadAttributeList(si.lpAttributeList, 1, 0, &size)) {
                if (UpdateProcThreadAttribute(si.lpAttributeList, 0, PROC_THREAD_ATTRIBUTE_HANDLE_LIST, streams,
                                              sizeof(streams), nullptr, nullptr) &&
                    CreateProcessW(nullptr, cmd.data(), nullptr, nullptr, TRUE,
                                   EXTENDED_STARTUPINFO_PRESENT | CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS,
                                   nullptr, tools.c_str(), &si.StartupInfo, &pi)) {
                    CloseHandle(pi.hThread);
                    process = pi.hProcess;
                    ++starts;
                }
                DeleteProcThreadAttributeList(si.lpAttributeList);
            }
        }
        CloseHandle(log);
        if (in)
            CloseHandle(in);
        if (out)
            CloseHandle(out);
        if (process && ack())
            return true;
        close();
        return false;
    }

    bool send(const std::string &line) {
        DWORD n;
        return process && WriteFile(input, line.data(), DWORD(line.size()), &n, nullptr) && n == line.size() &&
               ack();
    }
};

static void run() {
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    auto &q = queue();
    RunPrecache();
    Process p;
    if (!p.start()) {
        Log("mesh worker unavailable, using legacy scans");
        RunConverter();
    }
    if (q.stats) {
        Log("mesh incremental: delay_ms=%u limit=%u workers=%d", q.delay, q.limit,
            setting("MESHEMU_WORKERS", 2, 1, 6));
        p.sample(false);
    }
    unsigned batches = 0;
    ULONGLONG reported = 0;
    std::vector<ULONGLONG> latency;
    auto last = GetTickCount64();
    for (;;) {
        std::vector<Request> batch;
        unsigned depth, peak, duplicates, added;
        {
            std::unique_lock<std::mutex> lock(q.mu);
            while (q.pending.empty()) {
                if (q.stats) {
                    if (q.cv.wait_for(lock, std::chrono::seconds(10)) == std::cv_status::timeout)
                        break;
                } else
                    q.cv.wait(lock);
            }
            while (!q.pending.empty() && q.pending.size() < q.limit) {
                auto deadline = (std::min)(q.pending.front().time + 2 * q.delay, q.pending.back().time + q.delay);
                auto now = GetTickCount64();
                if (now >= deadline)
                    break;
                q.cv.wait_for(lock, std::chrono::milliseconds(deadline - now));
            }
            while (!q.pending.empty() && batch.size() < q.limit) {
                batch.push_back(std::move(q.pending.front()));
                q.pending.pop_front();
            }
        }
        if (!batch.empty()) {
            std::string line;
            for (auto &r : batch)
                line += r.key + " ";
            line.back() = '\n';
            ++batches;
            if (!p.send(line)) {
                p.close();
                if (!p.start() || !p.send(line)) {
                    p.close();
                    Log("mesh worker failed, recovering via legacy scan");
                    RunConverter();
                }
            }
            auto now = GetTickCount64();
            if (q.stats)
                for (auto &r : batch)
                    latency.push_back(now - r.time);
            std::lock_guard<std::mutex> lock(q.mu);
            for (auto &r : batch)
                q.active.erase(r.key);
        }
        auto now = GetTickCount64();
        auto attempts = q.attempts.load();
        if (q.stats && (!latency.empty() || reported != attempts) && now - last >= 10000) {
            {
                std::lock_guard<std::mutex> lock(q.mu);
                depth = unsigned(q.pending.size());
                peak = q.peak;
                duplicates = q.duplicates.load();
                added = q.added;
            }
            reported = attempts;
            p.sample(false);
            std::sort(latency.begin(), latency.end());
            double sum = 0;
            for (auto t : latency)
                sum += t;
            Log("mesh queue: added=%u dedup=%u depth=%u peak=%u batches=%u n=%zu mean_ms=%.2f p95_ms=%llu "
                "draw_wait_us=%llu draw_max_us=%llu draw_attempts=%llu build_lock_us=%llu build_lock_max_us=%llu",
                added, duplicates, depth, peak, batches, latency.size(), latency.empty() ? 0.0 : sum / latency.size(),
                latency.empty() ? 0ULL : latency[(95 * latency.size() - 1) / 100], q.drawUs.load(), q.drawMax.load(),
                attempts, q.lockUs.load(), q.lockMax.load());
            latency.clear();
            last = now;
        }
    }
}

// Only entered on an actual draw-time late-build attempt, never on a ready draw.
struct DrawTimer {
    LARGE_INTEGER begin{};
    DrawTimer() {
        if (enabled() && queue().stats)
            QueryPerformanceCounter(&begin);
    }
    ~DrawTimer() { finish(false); }
    void finish(bool lock) {
        if (!begin.QuadPart)
            return;
        LARGE_INTEGER end, freq;
        QueryPerformanceCounter(&end);
        QueryPerformanceFrequency(&freq);
        auto us = (end.QuadPart - begin.QuadPart) * 1000000ULL / freq.QuadPart;
        auto &q = queue();
        begin.QuadPart = 0;
        auto &maximum = lock ? q.lockMax : q.drawMax;
        (lock ? q.lockUs : q.drawUs) += us;
        auto old = maximum.load();
        while (old < us && !maximum.compare_exchange_weak(old, us)) {
        }
        if (!lock)
            ++q.attempts;
    }
};

// Publish the pair marker only after both immutable DXIL inputs are visible.
struct Dump {
    std::string ms, ps;
    std::vector<char> mesh, pixel;
    bool missing;
};
struct Writer {
    std::mutex mu;
    std::condition_variable cv;
    std::deque<Dump> work;
    std::unordered_set<std::string> seen, forced, precached;
};
static Writer &writer() {
    static Writer *w = new Writer;
    return *w;
}

static bool publish(const std::wstring &path, const std::vector<char> &bytes, bool &created) {
    WIN32_FILE_ATTRIBUTE_DATA info{};
    if (GetFileAttributesExW(path.c_str(), GetFileExInfoStandard, &info) && !info.nFileSizeHigh &&
        info.nFileSizeLow == bytes.size())
        return true;
    auto tmp = path + L"." + std::to_wstring(GetCurrentProcessId()) + L".part";
    FILE *f = _wfopen(tmp.c_str(), L"wb");
    if (!f)
        return false;
    bool ok = bytes.empty() || fwrite(bytes.data(), 1, bytes.size(), f) == bytes.size();
    if (fclose(f) || !ok || !MoveFileExW(tmp.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING)) {
        DeleteFileW(tmp.c_str());
        return false;
    }
    created = true;
    return true;
}

static void writeLoop() {
    SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    auto &w = writer();
    const auto dir = g_meshDump + L"\\";
    std::unordered_set<std::string> saved;
    for (;;) {
        Dump d;
        {
            std::unique_lock<std::mutex> lock(w.mu);
            w.cv.wait(lock, [&] { return !w.work.empty(); });
            d = std::move(w.work.front());
            w.work.pop_front();
        }
        auto key = d.ms + "_" + d.ps;
        bool changed = false, added = false;
        auto save = [&](const std::string &name, const std::vector<char> &bytes) {
            if (saved.count(name))
                return true;
            if (bytes.empty() || !publish(dir + Widen(name), bytes, changed))
                return false;
            saved.insert(name);
            return true;
        };
        bool ok = save(d.ms + ".ms.dxil", d.mesh) && (d.ps == "none" || save(d.ps + ".ps.dxil", d.pixel));
        if (ok && GetFileAttributesW((g_dir + L"precache\\" + Widen(d.ms) + L".vs10.dxil").c_str()) !=
                      INVALID_FILE_ATTRIBUTES) {
            std::lock_guard<std::mutex> lock(w.mu);
            if (!w.forced.erase(key)) {
                w.precached.insert(key);
                continue;
            }
        }
        if (!ok || !publish(dir + Widen(key) + L".pair", {}, added)) {
            Log("mesh dump failed: %s", key.c_str());
            std::lock_guard<std::mutex> lock(w.mu);
            w.seen.erase(key);
            continue;
        }
        if (added || changed || d.missing)
            submit(key, added);
    }
}

static void forcePair(const std::string &key) {
    auto &w = writer();
    std::lock_guard<std::mutex> lock(w.mu);
    w.forced.insert(key);
    if (w.precached.erase(key)) {
        auto i = key.find('_');
        w.work.push_back({key.substr(0, i), key.substr(i + 1), {}, {}, true});
        w.cv.notify_one();
    }
}

static void dump(const std::string &ms, const std::string &ps, const D3D12_SHADER_BYTECODE *a,
                 const D3D12_SHADER_BYTECODE *b, bool missing) {
    auto &w = writer();
    {
        std::lock_guard<std::mutex> lock(w.mu);
        if (!w.seen.insert(ms + "_" + ps).second) {
            ++queue().duplicates;
            return;
        }
    }
    auto copy = [](const D3D12_SHADER_BYTECODE *bc) {
        if (!bc)
            return std::vector<char>{};
        auto ptr = static_cast<const char *>(bc->pShaderBytecode);
        return std::vector<char>(ptr, ptr + bc->BytecodeLength);
    };
    Dump d{ms, ps, copy(a), copy(b), missing};
    {
        std::lock_guard<std::mutex> lock(w.mu);
        w.work.emplace_back(std::move(d));
    }
    w.cv.notify_one();
}

static void start() {
    std::thread(writeLoop).detach();
    std::thread(run).detach();
}
} // namespace incremental
