// Clock gate gated_clk_cell on the ASAP7 integrated clock gate.
// Replaces the upstream gated_clk_cell.v in the kit asap7. Same module name and ports.
//
// The upstream module computes the enable (`clk_en_bf_latch`) and the scan enable (`SE`) and
// then passes the clock ungated (`assign clk_out = clk_in`), so the design has no clock gate.
// Here the clock goes through the cell, with the enable of the upstream expression and the scan
// enable `pad_yy_icg_scan_en` as test enable.
module gated_clk_cell(
  clk_in,
  global_en,
  module_en,
  local_en,
  external_en,
  pad_yy_icg_scan_en,
  clk_out
);
input  clk_in;
input  global_en;
input  module_en;
input  local_en;
input  external_en;
input  pad_yy_icg_scan_en;
output clk_out;
wire   clk_en_bf_latch;
assign clk_en_bf_latch = (global_en && (module_en || local_en)) || external_en ;

ICGx1_ASAP7_75t_R u_icg (.CLK(clk_in), .ENA(clk_en_bf_latch), .SE(pad_yy_icg_scan_en), .GCLK(clk_out));

endmodule
