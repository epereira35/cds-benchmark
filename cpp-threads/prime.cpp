#include <iostream>
#include <vector>
#include <thread>
#include <chrono>
#include <sys/resource.h>
#include <atomic>
#include <cmath>

using namespace std;

const int MAX_NUM = 100000000;
const int NUM_THREADS = thread::hardware_concurrency();

bool is_prime(int n) {
    if (n < 2) return false;
    if (n == 2) return true;
    if (n % 2 == 0) return false;
    for (int i = 3; i <= (int) sqrt(n); i += 2) {
        if (n % i == 0) return false;
    }
    return true;
}

void check_primes(int start, int end, atomic<long long>& count) {
    for (int i = start; i <= end; i++) {
        if (is_prime(i)) {
            count++;
        }
    }
}

double get_cpu_time() {
    struct rusage usage;
    getrusage(RUSAGE_SELF, &usage);
    return usage.ru_utime.tv_sec + usage.ru_utime.tv_usec / 1e6 + usage.ru_stime.tv_sec + usage.ru_stime.tv_usec / 1e6;
}

long get_peak_memory_kb() {

    FILE* file = fopen("/proc/self/status", "r");
    if (!file) return 0;
    char line[256];
    long peak = 0;
    while (fgets(line, sizeof(line), file)) {
        if (sscanf(line, "VmRSS: %ld kB", &peak) == 1) {
            break;
        }
    }
    fclose(file);
    return peak;
}

int main() {
    atomic<long long> prime_count{0};

    int chunk = MAX_NUM / NUM_THREADS;

    auto wall_start = chrono::steady_clock::now();
    double cpu_start = get_cpu_time();

    vector<thread> threads;
    for (int i = 0; i < NUM_THREADS; i++) {
        int start = i * chunk + 1;
        int end = (i == NUM_THREADS - 1) ? MAX_NUM : (start + chunk - 1);
        threads.emplace_back(check_primes, start, end, ref(prime_count));
    }

    for (auto& t : threads) t.join();

    auto wall_end = chrono::steady_clock::now();
    double cpu_end = get_cpu_time();

    long mem_kb = get_peak_memory_kb();

    cout << "Primes found: " << prime_count << endl;
    cout << "Exec-time: " << chrono::duration<double>(wall_end - wall_start).count() << " seconds\n";
    cout << "CPU time : " << (cpu_end - cpu_start) << " seconds\n";
    cout << "Peak memory usage : " << mem_kb << " KB (" << mem_kb / 1024 << " MB)" << endl;

    return 0;
}
