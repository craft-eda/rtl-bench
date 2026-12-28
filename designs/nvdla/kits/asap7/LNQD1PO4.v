// Lock-up latch LNQD1PO4 on the ASAP7 D latch that is transparent while its clock pin is low.
// Replaces vlibs/LNQD1PO4.v (a flop on the falling edge of EN, which is not a latch) in the kit
// asap7. Same module name and ports.
//
// LNQD1 is the low-transparent latch of its library: Q follows D while EN is low and holds while
// EN is high. `DLLx1` is that function (`enable : !CLK`) with CLK = EN.
module LNQD1PO4 (
  D
 ,EN
 ,Q
 );
input D ;
input EN ;
output Q ;

DLLx1_ASAP7_75t_R u_lat (.CLK(EN), .D(D), .Q(Q));

endmodule
