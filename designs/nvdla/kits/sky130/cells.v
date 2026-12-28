// The sky130_fd_sc_hd cells that the files of this folder instantiate, as modules without a
// body and with the pins of the cell (without the supply pins). A consumer binds each to the
// library cell of the same name, as a black box.
//   dlclkp_1   clock gate, latch on the low phase: GCLK = CLK & latch(GATE)
//   sdlclkp_1  the same with a test enable: the latch holds GATE | SCE
//   dlxtn_1    D latch, transparent while GATE_N is low
module sky130_fd_sc_hd__dlclkp_1 (CLK, GATE, GCLK);
input CLK ;
input GATE ;
output GCLK ;
endmodule

module sky130_fd_sc_hd__sdlclkp_1 (CLK, GATE, SCE, GCLK);
input CLK ;
input GATE ;
input SCE ;
output GCLK ;
endmodule

module sky130_fd_sc_hd__dlxtn_1 (D, GATE_N, Q);
input D ;
input GATE_N ;
output Q ;
endmodule
