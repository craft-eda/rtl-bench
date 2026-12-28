// Clock gate CKLNQD12PO4 on the ASAP7 integrated clock gate.
// Replaces vlibs/CKLNQD12PO4.v (a negedge flop and an AND, which is not a latch clock gate) in the kit
// asap7. Same module name and ports.
//
// `ICGx1` has the test enable as SE and latches `ENA | SE` while CLK is low (statetable of
// the cell in the SEQ library), the function of the upstream model, with TE as SE.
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

ICGx1_ASAP7_75t_R u_icg (.CLK(CP), .ENA(E), .SE(TE), .GCLK(Q));

endmodule
