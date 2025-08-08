import java.lang.management.ManagementFactory;
import com.sun.management.OperatingSystemMXBean;

public class PerformanceMonitor {
    private static long startTime;
    private static long startUsedMemory;
    private static long peakMemory;

    // Add these to track CPU times
    private static long startProcessCpuTime;
    // private static long startProcessUserTime;

    private static OperatingSystemMXBean osBean;

    public static void start() {
        System.gc();
        startTime = System.nanoTime();

        Runtime runtime = Runtime.getRuntime();
        startUsedMemory = runtime.totalMemory() - runtime.freeMemory();
        peakMemory = startUsedMemory;

        osBean = (OperatingSystemMXBean) ManagementFactory.getOperatingSystemMXBean();
        startProcessCpuTime = osBean.getProcessCpuTime();
    }

    public static void trackPeakMemory() {
        Runtime runtime = Runtime.getRuntime();
        long currentUsedMemory = runtime.totalMemory() - runtime.freeMemory();
        if (currentUsedMemory > peakMemory) {
            peakMemory = currentUsedMemory;
        }
    }

    public static void stopAndPrint() {
        long endTime = System.nanoTime();
        Runtime runtime = Runtime.getRuntime();

        long endUsedMemory = runtime.totalMemory() - runtime.freeMemory();
        long usedMemoryDiff = (endUsedMemory - startUsedMemory) / (1024 * 1024);
        long peakMemoryMB = peakMemory / (1024 * 1024);

        long endProcessCpuTime = osBean.getProcessCpuTime();
        long cpuTimeUsedNanos = endProcessCpuTime - startProcessCpuTime;

        System.out.printf("Exec time: %.4f sec%n",
                (endTime - startTime) / 1_000_000_000.0);
        System.out.printf("CPU time : %.4f sec%n",
                cpuTimeUsedNanos / 1_000_000_000.0);
        System.out.printf("Approx. memory used: %d MB%n", usedMemoryDiff);
        System.out.printf("Approx. peak memory: %d MB%n", peakMemoryMB);
    }
}
