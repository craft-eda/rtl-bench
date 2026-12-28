// The ASAP7 (7.5 track, RVT) cells that the files of this folder instantiate, as modules
// without a body and with the pins of the cell (without the supply pins). A consumer binds each
// to the library cell of the same name, as a black box.
//   ICGx1  clock gate with a test enable: GCLK = CLK & latch(ENA | SE), latch open while CLK is low
//   DLLx1  D latch, transparent while CLK is low
module ICGx1_ASAP7_75t_R (CLK, ENA, SE, GCLK);
input CLK ;
input ENA ;
input SE ;
output GCLK ;
endmodule

module DLLx1_ASAP7_75t_R (CLK, D, Q);
input CLK ;
input D ;
output Q ;
endmodule
