fn main() {
    println!("Hello, world!");
    // Main goals for this project:
    // 1. Create a reasonably useful virtual tof camera and IMU
    // 2. Develop the compact SLAM algorithm consisting of these parts:
    //  a. Takes in tof camera data and converts it into a set of 3d points
    //  b. converts these 3d points into 3d features accurately (consisting of planar features)
    //  c. orients features to map based on estimated last location of the robot.
    //  d. reorients robot according to orientation of new features.
    // 3. develop an effective visualization tool for sensor input and SLAM output
    // 4. develop a virtual sandbox for testing algo
}
