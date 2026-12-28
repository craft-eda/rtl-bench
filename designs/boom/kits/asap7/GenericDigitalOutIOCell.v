// Output pad GenericDigitalOutIOCell as a black box, for the kit asap7.
// Replaces generated/GenericDigitalOutIOCell.v (`pad = oe ? o : 1'bz`, a tri-state in logic). ASAP7 has no open pad
// library, so the module has its ports and no body: a flow keeps it out of synthesis and binds nothing to it.
module GenericDigitalOutIOCell(
    output pad,
    input o,
    input oe
);
endmodule
