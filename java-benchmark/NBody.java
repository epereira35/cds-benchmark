
import java.util.ArrayList;
import java.util.List;

public class NBody {

    static class Body {
        double x, y, z;
        double vx, vy, vz;
        double fx, fy, fz;
        double mass;

        Body(double x, double y, double z, double vx, double vy, double vz, double mass) {
            this.x = x;
            this.y = y;
            this.z = z;
            this.vx = vx;
            this.vy = vy;
            this.vz = vz;
            this.mass = mass;
        }
    }

    static final double PI = 3.14159265358979323;
    static final double SOLAR_MASS = 4 * PI * PI;
    static final double DAYS_PER_YEAR = 365.24;
    static final double G = 6.674e-11;

    static Body sun = new Body(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, SOLAR_MASS);
    static Body jupiter = new Body(
            4.84143144246472090e+00,
            -1.16032004402742839e+00,
            -1.03622044471123109e-01,
            1.66007664274403694e-03 * DAYS_PER_YEAR,
            7.69901118419740425e-03 * DAYS_PER_YEAR,
            -6.90460016972063023e-05 * DAYS_PER_YEAR,
            9.54791938424326609e-04 * SOLAR_MASS);

    static Body saturn = new Body(
            8.34336671824457987e+00,
            4.12479856412430479e+00,
            -4.03523417114321381e-01,
            -2.76742510726862411e-03 * DAYS_PER_YEAR,
            4.99852801234917238e-03 * DAYS_PER_YEAR,
            2.30417297573763929e-05 * DAYS_PER_YEAR,
            2.85885980666130812e-04 * SOLAR_MASS);

    static Body uranus = new Body(
            1.28943695621391310e+01,
            -1.51111514016986312e+01,
            -2.23307578892655734e-01,
            2.96460137564761618e-03 * DAYS_PER_YEAR,
            2.37847173959480950e-03 * DAYS_PER_YEAR,
            -2.96589568540237556e-05 * DAYS_PER_YEAR,
            4.36624404335156298e-05 * SOLAR_MASS);

    static Body neptune = new Body(
            1.53796971148509165e+01,
            -2.59193146099879641e+01,
            1.79258772950371181e-01,
            2.68067772490389322e-03 * DAYS_PER_YEAR,
            1.62824170038242295e-03 * DAYS_PER_YEAR,
            -9.51592254519715870e-05 * DAYS_PER_YEAR,
            5.15138902046611451e-05 * SOLAR_MASS);

    public static void simulate(List<Body> bodies, int steps, double dt) {
        for (int step = 0; step < steps; step++) {

            for (Body body : bodies) {
                body.fx = body.fy = body.fz = 0.0;
            }

            for (int i = 0; i < bodies.size(); i++) {
                for (int j = i + 1; j < bodies.size(); j++) {
                    Body body1 = bodies.get(i);
                    Body body2 = bodies.get(j);

                    double dx = body1.x - body2.x;
                    double dy = body1.y - body2.y;
                    double dz = body1.z - body2.z;

                    double distance = Math.sqrt(dx * dx + dy * dy + dz * dz);
                    double force = G * body1.mass * body2.mass / (distance * distance);

                    double fx = force * dx / distance;
                    double fy = force * dy / distance;
                    double fz = force * dz / distance;

                    body1.fx -= fx;
                    body1.fy -= fy;
                    body1.fz -= fz;

                    body2.fx += fx;
                    body2.fy += fy;
                    body2.fz += fz;
                }
            }

            for (Body body : bodies) {
                body.vx += (body.fx / body.mass) * dt;
                body.vy += (body.fy / body.mass) * dt;
                body.vz += (body.fz / body.mass) * dt;

                body.x += body.vx * dt;
                body.y += body.vy * dt;
                body.z += body.vz * dt;
            }
        }
    }

    public static void main(String[] args) {
        int n = Integer.parseInt(args[0]);
        double dt = 0.1;

        List<Body> bodies = new ArrayList<>();
        bodies.add(sun);
        bodies.add(jupiter);
        bodies.add(saturn);
        bodies.add(uranus);
        bodies.add(neptune);

        long start = System.currentTimeMillis();
        simulate(bodies, n, dt);
        long end = System.currentTimeMillis();

        for (Body body : bodies) {
            System.out.printf("%.9e, %.9e, %.9e%n", body.x, body.y, body.z);
        }

        System.out.printf("Time elapsed: %.3f seconds%n", (end - start) / 1000.0);
    }
}
