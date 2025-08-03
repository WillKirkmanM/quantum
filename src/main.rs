mod quantum;
use quantum::QuantumSimulator;

fn main() {
    // --- Section 1: Introduction to Quantum Mechanics in Computing ---
    println!("--- Quantum Computing Theory Investigation ---");
    println!("This program simulates a simple quantum circuit to demonstrate core concepts:");
    println!("  - Qubits: The fundamental unit, capable of being in a superposition of states |0> and |1>.");
    println!("  - Superposition: The ability of a qubit to exist in multiple states simultaneously.");
    println!("  - Entanglement: A phenomenon where the state of two or more qubits is linked, regardless of distance.");
    println!("  - Measurement: The act of observing a qubit, which collapses its superposition into a single classical state (0 or 1).");
    println!();

    // --- Section 2: Building the Quantum Circuit (The Bell State) ---
    // A Bell state is a maximally entangled two-qubit state, a classic example of entanglement.
    // It is created by applying a Hadamard gate to the first qubit and then a CNOT gate.
    println!("1. Creating a Bell State Circuit:");
    
    // Create a new QuantumSimulator with 2 qubits.
    let num_qubits = 2;
    let mut simulator = QuantumSimulator::new(num_qubits);
    
    let q0 = 0;
    let q1 = 1;

    // Apply gates to the circuit using the simulator's methods.
    println!("   - Applying a Hadamard gate to qubit {}.", q0);
    simulator.apply_hadamard(q0);

    println!("   - Applying a CNOT gate with control {} and target {}.", q0, q1);
    simulator.apply_cnot(q0, q1);
    
    println!("   - The circuit is now configured to create an entangled Bell state.");
    println!();

    // --- Section 3: Simulating the Circuit and Measuring Results ---
    println!("2. Simulating and Measuring the Circuit:");
    println!("   The quantum state of the system is now a superposition of |00> and |11>.");
    println!("   When we measure the qubits, we will observe one of these two outcomes with equal probability.");

    // Perform multiple measurements and print the results.
    let num_measurements = 10;
    let outcomes = simulator.run_and_analyze(num_measurements);

    println!();
    println!("   --- Measurement Results ---");
    for (outcome, count) in &outcomes {
        println!("   - Outcome |{}> observed {} times.", outcome, count);
    }
    println!();

    // --- Section 4: Discussing Quantum Complexity Theory ---
    println!("3. Analysis and Quantum Complexity Classes:");
    println!("   This simple Bell state circuit is an example of a quantum algorithm. While trivial, it highlights the power of quantum mechanics.");
    println!();
    println!("   **Quantum Complexity Classes:**");
    println!("   The performance of algorithms is categorized into complexity classes. For quantum computing, a key class is BQP.");
    println!();
    println!("   **BQP (Bounded-Error Quantum Polynomial Time):**");
    println!("   This is the set of decision problems that can be solved by a quantum computer in polynomial time with an error probability of at most 1/3.");
    println!("   - It is the quantum analogue of the classical complexity class BPP (Bounded-Error Probabilistic Polynomial Time).");
    println!("   - Problems in BQP are considered 'efficiently solvable' by a quantum computer.");
    println!("   - Examples of problems believed to be in BQP but not in BPP include integer factorization (Shor's algorithm) and finding the period of a function (Deutsch-Jozsa algorithm).");
    println!();
    println!("   **Exponential Speedup:**");
    println!("   For a classical computer to simulate an N-qubit system, the computational resources (memory and time) required grow exponentially (as $2^N$).");
    println!("   A quantum computer, however, can manipulate this state directly, offering a potential exponential speedup for certain problems.");
    println!();
    println!("   **Conclusion:**");
    println!("   This simulation, despite being on a classical computer, provides a glimpse into the behavior of a quantum system. The ability to manipulate superposition and entanglement is the source of the power of quantum computers and the reason they can tackle problems in the BQP complexity class that are intractable for classical computers.");
}
