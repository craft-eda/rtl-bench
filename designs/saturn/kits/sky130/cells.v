// The pad cell of sky130_ef_io that the files of this folder instantiate, as a module without a
// body, with the pins of the GPIO pad that they connect (as the pad adapter of the corpus
// declares it; the supply pins and the other pad pins stay unconnected, the I/O ring connects
// them by abutment). A consumer binds it to the library cell of the same name, as a black box.
module sky130_ef_io__gpiov2_pad_wrapped (
  input        OUT,
  input        OE_N,
  input  [2:0] DM,
  input        INP_DIS,
  input        SLOW,
  input        VTRIP_SEL,
  input        IB_MODE_SEL,
  input        HLD_H_N,
  input        HLD_OVR,
  input        ENABLE_H,
  input        ENABLE_INP_H,
  input        ENABLE_VDDA_H,
  input        ENABLE_VSWITCH_H,
  input        ENABLE_VDDIO,
  input        ANALOG_EN,
  input        ANALOG_SEL,
  input        ANALOG_POL,
  output       IN,
  output       TIE_HI_ESD,
  output       TIE_LO_ESD,
  inout wire   PAD
);
endmodule
