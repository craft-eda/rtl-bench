// Modified by pulp-benchmarks: replaced the RAM implementation with a black box.
//RAM : RAMDP_80X9_GL_M2_E2
//Technology : TSMC16FFLR
//Compiler version: FINAL.1 - 2017-05-23.14:46:11
(* black_box, syn_black_box = 1 *)
module RAMDP_80X9_GL_M2_E2 (
  CLK_R,
  CLK_W,
  RE,
  WE,
  RADR_6,
  RADR_5,
  RADR_4,
  RADR_3,
  RADR_2,
  RADR_1,
  RADR_0,
  WADR_6,
  WADR_5,
  WADR_4,
  WADR_3,
  WADR_2,
  WADR_1,
  WADR_0,
  WD_8,
  WD_7,
  WD_6,
  WD_5,
  WD_4,
  WD_3,
  WD_2,
  WD_1,
  WD_0,
  RD_8,
  RD_7,
  RD_6,
  RD_5,
  RD_4,
  RD_3,
  RD_2,
  RD_1,
  RD_0,
  IDDQ,
  SVOP_1,
  SVOP_0,
  SLEEP_EN_7,
  SLEEP_EN_6,
  SLEEP_EN_5,
  SLEEP_EN_4,
  SLEEP_EN_3,
  SLEEP_EN_2,
  SLEEP_EN_1,
  SLEEP_EN_0,
  RET_EN
);
input CLK_R, CLK_W, RE, WE, RADR_6, RADR_5, RADR_4, RADR_3, RADR_2, RADR_1, RADR_0, WADR_6, WADR_5, WADR_4, WADR_3, WADR_2, WADR_1, WADR_0, WD_8, WD_7, WD_6, WD_5, WD_4, WD_3, WD_2, WD_1, WD_0, IDDQ, SVOP_1, SVOP_0, SLEEP_EN_7, SLEEP_EN_6, SLEEP_EN_5, SLEEP_EN_4, SLEEP_EN_3, SLEEP_EN_2, SLEEP_EN_1, SLEEP_EN_0, RET_EN;
output RD_8, RD_7, RD_6, RD_5, RD_4, RD_3, RD_2, RD_1, RD_0;
endmodule
