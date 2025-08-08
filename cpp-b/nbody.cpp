#include <iostream>
#include <vector>
#include <cmath>
#include <chrono>
#include <iomanip>
#include <sys/resource.h> 
#include <unistd.h>

class Body {
public:
    double x,y,z;
    double vx,vy,vz;
    double fx,fy,fz;
    double mass;

    Body(double x, double y, double z, double vx, double vy, double vz, double mass):
        x(x), y(y), z(z), vx(vx), vy(vy), vz(vz), mass(mass), fx(0.0), fy(0.0), fz(0.0) {}

    void resetForces(){
        fx = fy = fz = 0.0;
    }
    void updateVelocity(double dt){
        vx += (fx/mass) * dt;
        vy += (fy/mass) * dt;
        vz += (fz/mass) * dt;
    }
    void updatePosition(double dt){
        x += vx * dt;
        y += vy * dt;
        z += vz * dt;
    }
};

static constexpr double PI = 3.14159265358979323;
static constexpr double SOLAR_MASS = 4 * PI * PI;
static constexpr double DAYS_PER_YEAR = 365.24;
static constexpr double G = 6.674e-11;

Body sun(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, SOLAR_MASS);
Body jupiter(4.84143144246472090e+00, -1.16032004402742839e+00, -1.03622044471123109e-01,
             1.66007664274403694e-03 * DAYS_PER_YEAR, 7.69901118419740425e-03 * DAYS_PER_YEAR,
             -6.90460016972063023e-05 * DAYS_PER_YEAR, 9.54791938424326609e-04 * SOLAR_MASS);
Body saturn(8.34336671824457987e+00, 4.12479856412430479e+00, -4.03523417114321381e-01,
            -2.76742510726862411e-03 * DAYS_PER_YEAR, 4.99852801234917238e-03 * DAYS_PER_YEAR,
            2.30417297573763929e-05 * DAYS_PER_YEAR, 2.85885980666130812e-04 * SOLAR_MASS);
Body uranus(1.28943695621391310e+01, -1.51111514016986312e+01, -2.23307578892655734e-01,
            2.96460137564761618e-03 * DAYS_PER_YEAR, 2.37847173959480950e-03 * DAYS_PER_YEAR,
            -2.96589568540237556e-05 * DAYS_PER_YEAR, 4.36624404335156298e-05 * SOLAR_MASS);
Body neptune(1.53796971148509165e+01, -2.59193146099879641e+01, 1.79258772950371181e-01,
             2.68067772490389322e-03 * DAYS_PER_YEAR, 1.62824170038242295e-03 * DAYS_PER_YEAR,
             -9.51592254519715870e-05 * DAYS_PER_YEAR, 5.15138902046611451e-05 * SOLAR_MASS);

class NBody{
private:
    std::vector<Body> bodies;

public:
    NBody(){
        bodies.push_back(sun);
        bodies.push_back(jupiter);
        bodies.push_back(saturn);
        bodies.push_back(uranus);
        bodies.push_back(neptune);
    }

    void calculateForce(){
        for(auto& body : bodies){
            body.resetForces();
        }
        for(size_t i=0; i<bodies.size(); i++){
            for(size_t j=i+1; j<bodies.size(); j++){
                Body& body1 = bodies[i];
                Body& body2 = bodies[j];

                double dx = body1.x - body2.x;
                double dy = body1.y - body2.y;
                double dz = body1.z - body2.z;

                double distance = std::sqrt(dx*dx + dy*dy + dz*dz);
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
    }

    void updateBodies(double dt){
        for(auto& body : bodies){
            body.updatePosition(dt);
            body.updateVelocity(dt);
        }
    }

    void simulate(int steps, double dt){
        for(int step=0; step<steps; step++){
            calculateForce();
            updateBodies(dt);
        }
    }
};

long getMemoryUsageKB() {

    struct rusage usage;
    getrusage(RUSAGE_SELF, &usage);

    return usage.ru_maxrss;
}

void printCpuTimes() {
    struct rusage usage;
    getrusage(RUSAGE_SELF, &usage);
    double user_sec = usage.ru_utime.tv_sec + usage.ru_utime.tv_usec / 1e6;
    double sys_sec = usage.ru_stime.tv_sec + usage.ru_stime.tv_usec / 1e6;
    std::cout << "CPU user time: " << user_sec << " sec" << std::endl;
    std::cout << "CPU sys time:  " << sys_sec << " sec" << std::endl;
}

int main(int argc, char* argv[]){
    if(argc != 2){
        std::cerr << "Usage: " << argv[0] << " <steps>" << std::endl;
        return 1;
    }

    int n = std::stoi(argv[1]);
    double dt = 0.1;

    NBody nbody;


    long memBefore = getMemoryUsageKB();

    auto start = std::chrono::high_resolution_clock::now();

    nbody.simulate(n, dt);

    auto end = std::chrono::high_resolution_clock::now();

    long memAfter = getMemoryUsageKB();

    auto duration = std::chrono::duration_cast<std::chrono::milliseconds>(end - start);
    std::cout << "Wall-clock time: " << std::fixed << std::setprecision(3) 
              << duration.count() / 1000.0 << " seconds" << std::endl;

    printCpuTimes();


    std::cout << "Approx. peak memory usage: " << (memAfter > memBefore ? memAfter : memBefore) << " KB" << std::endl;
    

    std::cout << "Approx. average memory usage: " << ((memAfter + memBefore) / 2) << " KB" << std::endl;

    return 0;
}
