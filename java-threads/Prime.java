public class Prime extends Thread {
    static final int MAX_NUM = 100_000_000;
    static final int NUM_THREADS = Runtime.getRuntime().availableProcessors();

    int start, end;
    long count = 0;

    Prime(int start, int end) {
        this.start = start;
        this.end = end;
    }

    static boolean isPrime(int n) {
        if (n < 2) return false;
        if (n == 2) return true;
        if (n % 2 == 0) return false;
        int limit = (int) Math.sqrt(n);
        for (int i = 3; i <= limit; i += 2) {
            if (n % i == 0) return false;
        }
        return true;
    }

    public void run() {
        for (int i = start; i <= end; i++) {
            if (isPrime(i)) count++;
        }
    }

    public static void main(String[] args) throws InterruptedException {
        int chunk = MAX_NUM / NUM_THREADS;
        Prime[] threads = new Prime[NUM_THREADS];

        long wallStart = System.nanoTime();

        for (int i = 0; i < NUM_THREADS; i++) {
            int start = i * chunk + 1;
            int end = (i == NUM_THREADS - 1) ? MAX_NUM : (start + chunk - 1);
            threads[i] = new Prime(start, end);
            threads[i].start();
        }

        long totalPrimes = 0;
        for (Prime t : threads) {
            t.join();
            totalPrimes += t.count;
        }

        long wallEnd = System.nanoTime();

        long memUsed = (Runtime.getRuntime().totalMemory() - Runtime.getRuntime().freeMemory()) / 1024;

        System.out.println("Primes found: " + totalPrimes);
        System.out.printf("Exec time: %.3f seconds\n", (wallEnd - wallStart) / 1e9);
        System.out.printf("Memory usage: %d KB (%.2f MB)\n", memUsed, memUsed / 1024.0);
    }
}
