// The ASAP7 (7.5 track, RVT) cell that the files of this folder instantiate, as a module
// without a body and with the pins of the cell (without the supply pins). A consumer binds it
// to the library cell of the same name, as a black box.
//   ICGx1  clock gate with a test enable: GCLK = CLK & latch(ENA | SE), latch open while CLK is low
module ICGx1_ASAP7_75t_R (CLK, ENA, SE, GCLK);
input CLK ;
input ENA ;
input SE ;
output GCLK ;
endmodule
