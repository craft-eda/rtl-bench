// Clock gate CKLNQD12 on the sky130_fd_sc_hd integrated clock gate.
// Replaces vlibs/CKLNQD12.v (a negedge flop and an AND, which is not a latch clock gate) in the
// kit sky130. Same module name and ports.
//
// The upstream model gates with `E | TE` (TE is the scan test enable). The sky130 cell
// `dlclkp` has no test enable, so TE is OR-ed into the enable in front of the cell: the same
// function. The only user of this module, NV_CLK_gate_power, ties TE to 0, and the OR folds away.
module CKLNQD12 (
  TE
 ,E
 ,CP
 ,Q
 );
input TE ;
input E ;
input CP ;
output Q ;

sky130_fd_sc_hd__dlclkp_1 u_icg (.CLK(CP), .GATE(E | TE), .GCLK(Q));

endmodule
