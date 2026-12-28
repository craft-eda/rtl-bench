// Clock gate CKLNQD12PO4 on the sky130_fd_sc_hd integrated clock gate with test enable.
// Replaces vlibs/CKLNQD12PO4.v (a negedge flop and an AND, which is not a latch clock gate) in
// the kit sky130. Same module name and ports.
//
// TE is the scan test enable: the cell `sdlclkp` has it as SCE and latches `GATE | SCE`, the
// function of the upstream model. The RAM wrappers (rams/synth) drive TE from scan_en or from
// the MBIST and debug state, so the pin is in use.
module CKLNQD12PO4 (
  TE
 ,E
 ,CP
 ,Q
 );
input TE ;
input E ;
input CP ;
output Q ;

sky130_fd_sc_hd__sdlclkp_1 u_icg (.CLK(CP), .GATE(E), .SCE(TE), .GCLK(Q));

endmodule
