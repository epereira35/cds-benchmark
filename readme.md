## Program summary
I have implemented N body simulation in python, c++, rust and java. N-Body sim uses lots of computation which is ideal for testing raw speed and efficiency.

## Performance Comparison

| Metric            | C++ (optimized)    | Rust (optimized)  | Java               | Python             | PyPy (JIT optimized)  |
|-------------------|--------------------|-------------------|--------------------|--------------------|-----------------------|
| Execution time    | 6.576 sec          | 6.937 sec         | 8.7049 sec         | 987.27 sec         | 4.090 sec             |
| CPU time          | 6.576 sec          | 6.936 sec         | 8.7100 sec         | 984.51 sec         | 4.0898 sec            |
| Peak memory       | 2916 KB            | 3204 KB           | 2120 KB            | 9.45 MB            | 63.67 MB              |

### Notes:
- **C++ optimized:** Compiled with `-O3` flag for maximum optimization.
- **Rust optimized:** Compiled using the `--release` flag to enable optimizations.
- **PyPy:** Uses JIT compilation which greatly speeds up Python code execution compared to cPython, but increases memory usage.

---

### Analysis and Observations

- **Fastest Compiled Language:**  
  C++ is the fastest compiled language, with the best speed and low memory use.

- **pypy Performance:**  
  pypy (a Python flavor) uses JIT to run Python much faster than standard Python. However, it uses more memory.

- **Slowest Language:**  
  Python (cPython) is the slowest, as it is interpreted and executes line by line.

- **Memory:**  
  C++ and Rust uses the least memory among compiled languages. Java uses moderate memory and runs a bit slower. PyPy uses more memory to get faster speed. Python uses moderate memory but is very slow.

- **Reliability:**  
  C++, Rust and Java offer strong performance and reliability. Rust adds extra safety with strict checks, since it is strongly typed. Python focuses more on ease of development and flexibility.

- **Development Time vs Performance:**  
  - **C++ and Rust:** Take more time and skill to develop but give the best performance and efficiency. Rust adds memory safety.  
  - **Java:** Balances decent performance with managed memory but has JVM overhead.  
  - **Python:** Fast to develop but slow to run.

---

# Multi Processing Benchmark:
Done using prime number calculation using multithreading

## Multithreading Performance Observations

| Language | Primes Found | Execution Time (s) | CPU Time (s) | Peak Memory Usage |
|----------|--------------|--------------------|--------------|-------------------|
| C++      | 5,761,455    | 4.492              | 54.485       | 3 MB              |
| Rust     | 5,761,455    | 4.495              | 54.770       | 2 MB              |
| Java     | 5,761,455    | 4.557              | -            | 1.71 MB           |
| Python   | 5,761,455    | 197.331            | -            | 13.41 MB          |

- C++, Rust and Java show best multithreading performance.
- Python’s multiprocessing version is significantly slower due to overhead, despite parallelism.
- Java uses the least memory.

---

## CPU Usage Graphs for Prime Number Multithreading

### C++

![C++ CPU Usage](images/cpp-threads.png "C++ CPU Usage")

### Rust

![Rust CPU Usage](images/rust-threads.png "Rust CPU Usage")

### Java

![Java CPU Usage](images/java-threads.png "Java CPU Usage")

### Python

![Python CPU Usage](images/python-mp-s.png "Python CPU Usage") ![Python CPU Usage](images/python-mp-e.png "Python CPU Usage")

---

## Stability under Load and Ease of Debugging

- **Stability under Load:**  
  Compiled languages like C++ and Rust exhibit high stability when subjected to heavy CPU and memory loads. Rust’s strict compile-time safety checks help prevent common concurrency and memory errors. Java’s managed JVM environment improves stability by handling memory and thread management, though garbage collection pauses can occasionally cause minor performance interruptions. Python’s interpreted nature and Global Interpreter Lock (GIL) limit its stability and scalability for CPU-bound multithreaded workloads, and multiprocessing overhead may further impact reliability.

- **Ease of Debugging:**  
  Python is easy to debug due to its simple syntax, dynamic typing, and extensive debugging tools. Java also offers debugging capabilities supported by mature IDEs and runtime diagnostics. Rust’s compiler delivers detailed error messages that prevent many bugs early but requires familiarity with its strict rules. Debugging C++ can be challenging because of manual memory management and potential unknown behaviors.

---

**Reference:** [The Benchmarks Game](https://benchmarksgame-team.pages.debian.net/benchmarksgame/)