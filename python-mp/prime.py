import time
import os
import psutil
from multiprocessing import Pool, cpu_count

MAX_NUM = 100_000_000
NUM_PROCESSES = cpu_count()

def isprime(n):
    if n < 2:
        return False
    if n == 2:
        return True
    if n % 2 == 0:
        return False
    i = 3
    while i * i <= n:
        if n % i == 0:
            return False
        i += 2
    return True

def count_primes_in_range(rng):
    start, end = rng
    count = 0
    for n in range(start, end + 1):
        if isprime(n):
            count += 1
    return count

def split_ranges(max_num, num_chunks):
    chunk_size = max_num // num_chunks
    ranges = []
    for i in range(num_chunks):
        start = i * chunk_size + 1
        end = max_num if i == num_chunks - 1 else (start + chunk_size -1)
        ranges.append((start, end))
    return ranges

if __name__ == "__main__":
    process = psutil.Process(os.getpid())

    ranges = split_ranges(MAX_NUM, NUM_PROCESSES)

    cpu_start = time.process_time()
    wall_start = time.time()

    with Pool(NUM_PROCESSES) as pool:
        results = pool.map(count_primes_in_range, ranges)

    wall_time = time.time() - wall_start
    cpu_time = time.process_time() - cpu_start
    mem_info = process.memory_info()

    total_primes = sum(results)

    print(f"Primes found: {total_primes}")
    print(f"Execution time: {wall_time:.3f} seconds")
    print(f"CPU time: {cpu_time:.3f} seconds")
    print(f"Memory usage (RSS): {mem_info.rss / 1024 / 1024:.2f} MB")
