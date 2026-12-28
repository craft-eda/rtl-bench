// Lock-up latch LNQD1PO4 on the sky130_fd_sc_hd latch that is transparent while its enable is low.
// Replaces vlibs/LNQD1PO4.v (a flop on the falling edge of EN, which is not a latch) in the kit
// sky130. Same module name and ports.
//
// LNQD1 is the low-transparent latch of its library (LHQD1 is the high-transparent one): Q
// follows D while EN is low and holds while EN is high. `dlxtn` is that function with
// GATE_N = EN. The only users are the lock-up latches of the RAM scan chains in rams/synth.
module LNQD1PO4 (
  D
 ,EN
 ,Q
 );
input D ;
input EN ;
output Q ;

sky130_fd_sc_hd__dlxtn_1 u_lat (.D(D), .GATE_N(EN), .Q(Q));

endmodule
