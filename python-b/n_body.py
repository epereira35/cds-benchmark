import sys
import time
import resource
import gc

class Body:
    def __init__(self,x,y,z,vx,vy,vz, mass):
        self.x = x
        self.y = y
        self.z = z
        self.vx = vx
        self.vy = vy
        self.vz = vz
        self.mass = mass
PI = 3.14159265358979323
SOLAR_MASS = 4 * PI * PI
DAYS_PER_YEAR = 365.24
G = 6.674e-11

sun = Body(0.0, 0.0, 0.0 ,0.0, 0.0, 0.0, SOLAR_MASS)
jupiter = Body(4.84143144246472090e+00,
              -1.16032004402742839e+00,
              -1.03622044471123109e-01,
                1.66007664274403694e-03 * DAYS_PER_YEAR,
                 7.69901118419740425e-03 * DAYS_PER_YEAR,
                 -6.90460016972063023e-05 * DAYS_PER_YEAR,
                9.54791938424326609e-04 * SOLAR_MASS)
saturn = Body(8.34336671824457987e+00,
                4.12479856412430479e+00,
                -4.03523417114321381e-01,
               -2.76742510726862411e-03 * DAYS_PER_YEAR,
                4.99852801234917238e-03 * DAYS_PER_YEAR,
                2.30417297573763929e-05 * DAYS_PER_YEAR,
               2.85885980666130812e-04 * SOLAR_MASS)
uranus = Body(1.28943695621391310e+01,
                -1.51111514016986312e+01,
                -2.23307578892655734e-01,
               2.96460137564761618e-03 * DAYS_PER_YEAR,
                2.37847173959480950e-03 * DAYS_PER_YEAR,
                -2.96589568540237556e-05 * DAYS_PER_YEAR,
               4.36624404335156298e-05 * SOLAR_MASS)
neptune = Body(1.53796971148509165e+01,
                 -2.59193146099879641e+01,
                 1.79258772950371181e-01,
                2.68067772490389322e-03 * DAYS_PER_YEAR,
                 1.62824170038242295e-03 * DAYS_PER_YEAR,
                 -9.51592254519715870e-05 * DAYS_PER_YEAR,
                5.15138902046611451e-05 * SOLAR_MASS)

# For each pair of bodies:
#   - Calculate distance between them
#   - Calculate gravitational force magnitude
#   - Break force into x, y, z components
#   - Add to total force on each body

def simulate(bodies, steps, dt):
    for step in range(steps):

        for body in bodies:
            body.fx = body.fy = body.fz = 0.0
        
        for i in range(len(bodies)):
            for j in range(i + 1, len(bodies)):
                body1 = bodies[i]
                body2 = bodies[j]

                dx = body1.x - body2.x
                dy = body1.y - body2.y
                dz = body1.z - body2.z

                distance = (dx*dx + dy*dy + dz*dz)**0.5
                force_magnitude = G * body1.mass * body2.mass / (distance * distance)

                fx = force_magnitude * dx / distance
                fy = force_magnitude * dy / distance
                fz = force_magnitude * dz / distance
                
                body1.fx -= fx
                body1.fy -= fy
                body1.fz -= fz
                
                body2.fx += fx
                body2.fy += fy
                body2.fz += fz
        
        for body in bodies:
            body.vx += (body.fx / body.mass) * dt
            body.vy += (body.fy / body.mass) * dt
            body.vz += (body.fz / body.mass) * dt

            body.x += body.vx * dt
            body.y += body.vy * dt
            body.z += body.vz * dt

def main():

    # gc.collect()
    # gc.set_debug(gc.DEBUG_UNCOLLECTABLE)

    start_time = time.perf_counter()
    usage_start = resource.getrusage(resource.RUSAGE_SELF)

    bodies = [sun, jupiter, saturn, uranus, neptune]
    simulate(bodies,10000000,0.1)

    end_time = time.perf_counter()
    usage_end = resource.getrusage(resource.RUSAGE_SELF)

    wall_time = end_time - start_time
    cpu_time_user = usage_end.ru_utime - usage_start.ru_utime
    cpu_time_sys = usage_end.ru_stime - usage_start.ru_stime

    mem_peak = usage_end.ru_maxrss / 1024

    # gc_counts = gc.get_count()

    print(f"Wall-clock time: {wall_time:.4f} sec")
    print(f"CPU time (user): {cpu_time_user:.4f} sec")
    print(f"CPU time (sys): {cpu_time_sys:.4f} sec")
    print(f"Peak memory: {mem_peak:.2f} MB")
    # print(f"GC counts: {gc_counts}")
    


if __name__ == "__main__":
    main()