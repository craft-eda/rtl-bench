// Output pad GenericDigitalOutIOCell on the GPIO pad of sky130_ef_io.
// Replaces generated/GenericDigitalOutIOCell.v (`pad = oe ? o : 1'bz`, a tri-state in logic) in the kit
// sky130. Same module name and ports.
//
// The pad pins follow the pad adapter of a driving pad (the sky130_fd_io user guide, Table 102): the
// driver is on while `oe` is 1 (OE_N = ~oe, OUT = o) in the strong push-pull mode (DM = 110, the
// adapter's mode for drive_strength[0] = 1); the input buffer is off (INP_DIS = 1). The enables ENABLE_H, ENABLE_VDDA_H, ENABLE_INP_H and HLD_H_N come from
// the TIE_HI_ESD pin, ENABLE_VSWITCH_H from TIE_LO_ESD, ENABLE_VDDIO is 1; the analog
// multiplexer, the hold override, the slow edge, the input thresholds (IB_MODE_SEL, VTRIP_SEL)
// are 0 (CMOS thresholds of the I/O supply).
module GenericDigitalOutIOCell(
    output pad,
    input o,
    input oe
);
  wire tie_hi, tie_lo;
  sky130_ef_io__gpiov2_pad_wrapped u_pad (
    .PAD              ( pad     ),
    .IN               (         ),
    .OUT              ( o       ),
    .OE_N             ( ~oe     ),
    .DM               ( 3'b110  ),
    .INP_DIS          ( 1'b1    ),
    .ENABLE_H         ( tie_hi  ),
    .ENABLE_VDDA_H    ( tie_hi  ),
    .ENABLE_VDDIO     ( 1'b1    ),
    .ENABLE_INP_H     ( tie_hi  ),
    .HLD_H_N          ( tie_hi  ),
    .ENABLE_VSWITCH_H ( tie_lo  ),
    .HLD_OVR          ( 1'b0    ),
    .ANALOG_EN        ( 1'b0    ),
    .ANALOG_SEL       ( 1'b0    ),
    .ANALOG_POL       ( 1'b0    ),
    .IB_MODE_SEL      ( 1'b0    ),
    .VTRIP_SEL        ( 1'b0    ),
    .SLOW             ( 1'b0    ),
    .TIE_HI_ESD       ( tie_hi  ),
    .TIE_LO_ESD       ( tie_lo  )
  );
endmodule
