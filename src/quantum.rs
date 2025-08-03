use num_complex::Complex64;
use rand::{rng, Rng};
use std::collections::HashMap;

/// A struct to encapsulate the state and operations of a quantum circuit.
/// Instead of a circuit object, we will directly store and manipulate the
/// quantum state vector, which is a vector of complex amplitudes.
pub struct QuantumSimulator {
    /// The state vector of the quantum system. Its size is 2^num_qubits.
    state: Vec<Complex64>,
    /// The number of qubits in the system.
    num_qubits: usize,
}

impl QuantumSimulator {
    /// Creates a new `QuantumSimulator` with a specified number of qubits.
    /// The initial state is set to |0...0>, where the amplitude of the
    /// |0...0> state is 1 and all others are 0.
    pub fn new(num_qubits: usize) -> Self {
        let size = 1 << num_qubits; // Calculate 2^num_qubits
        let mut state = vec![Complex64::new(0.0, 0.0); size];
        state[0] = Complex64::new(1.0, 0.0); // Set the |0...0> state amplitude to 1

        Self {
            state,
            num_qubits,
        }
    }

    /// Applies a Hadamard gate to a specified qubit.
    /// The Hadamard gate transforms the state vector. For each basis state |x>,
    /// the new state is a superposition of |x> and the state with the `qubit_id`-th
    /// bit flipped. The amplitudes are adjusted accordingly.
    pub fn apply_hadamard(&mut self, qubit_id: usize) {
        let mut new_state = vec![Complex64::new(0.0, 0.0); self.state.len()];
        let factor = 1.0 / (2.0f64).sqrt();
        let q_mask = 1 << qubit_id;

        for i in 0..self.state.len() {
            if self.state[i].norm() > 0.0 {
                // The new amplitude for the basis state |i> is a superposition
                // of the amplitudes from the original states |i> and |i ^ q_mask>.
                let i_prime = i ^ q_mask;
                let original_amplitude = self.state[i];

                // If the `qubit_id`-th bit of `i` is 0, we add `original_amplitude`
                // to the new state's `i` and `i_prime` components.
                if (i & q_mask) == 0 {
                    new_state[i] += original_amplitude * factor;
                    new_state[i_prime] += original_amplitude * factor;
                }
                // If the `qubit_id`-th bit of `i` is 1, we add `original_amplitude`
                // to the new state's `i_prime` component and subtract it from the
                // `i` component.
                else {
                    new_state[i] += original_amplitude * factor;
                    new_state[i_prime] -= original_amplitude * factor;
                }
            }
        }

        self.state = new_state;
    }

    /// Applies a CNOT gate with a control and target qubit.
    /// The CNOT gate flips the target qubit if the control qubit is |1>.
    /// This means we swap the amplitudes of states |...1...0...> and |...1...1...>.
    pub fn apply_cnot(&mut self, control_id: usize, target_id: usize) {
        let c_mask = 1 << control_id;
        let t_mask = 1 << target_id;

        // We iterate over half the state vector because each pair of states
        // being swapped will be found once.
        for i in 0..self.state.len() {
            // Check if the control bit is 1.
            if (i & c_mask) != 0 {
                // If so, get the index of the state with the target bit flipped.
                let i_prime = i ^ t_mask;
                
                // Swap the amplitudes of the two states.
                let temp = self.state[i];
                self.state[i] = self.state[i_prime];
                self.state[i_prime] = temp;
            }
        }
    }

    /// Simulates the circuit multiple times and tallies the measurement outcomes.
    /// This method performs a probabilistic measurement based on the amplitudes
    /// in the state vector.
    pub fn run_and_analyze(&self, num_measurements: usize) -> HashMap<String, usize> {
        let mut outcomes = HashMap::new();
        let mut rng = rng();
        
        let mut cumulative_probabilities: Vec<f64> = Vec::with_capacity(self.state.len());
        let mut current_sum = 0.0;
        for amplitude in &self.state {
            current_sum += amplitude.norm_sqr();
            cumulative_probabilities.push(current_sum);
        }

        for _ in 0..num_measurements {
            let rand_val: f64 = rng.random();
            
            // Find the state that corresponds to the random value.
            for (i, &prob) in cumulative_probabilities.iter().enumerate() {
                if rand_val <= prob {
                    // Convert the index `i` to a bit string representation of the state.
                    let mut outcome_str = String::with_capacity(self.num_qubits);
                    for j in (0..self.num_qubits).rev() {
                        if (i & (1 << j)) != 0 {
                            outcome_str.push('1');
                        } else {
                            outcome_str.push('0');
                        }
                    }

                    // Increment the count for this outcome.
                    *outcomes.entry(outcome_str).or_insert(0) += 1;
                    break;
                }
            }
        }
        outcomes
    }
}
