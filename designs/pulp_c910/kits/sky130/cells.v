// The sky130_fd_sc_hd cell that the files of this folder instantiate, as a module without a
// body and with the pins of the cell (without the supply pins). A consumer binds it to the
// library cell of the same name, as a black box.
//   sdlclkp_1  clock gate with a test enable: the latch holds GATE | SCE while CLK is low
module sky130_fd_sc_hd__sdlclkp_1 (CLK, GATE, SCE, GCLK);
input CLK ;
input GATE ;
input SCE ;
output GCLK ;
endmodule
