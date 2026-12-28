// Input pad GenericDigitalInIOCell as a black box, for the kit asap7.
// Replaces generated/GenericDigitalInIOCell.v (`i = ie ? pad : 0`, a gate in logic). ASAP7 has no open pad library, so
// the module has its ports and no body: a flow keeps it out of synthesis and binds nothing to it.
module GenericDigitalInIOCell(
    input pad,
    output i,
    input ie
);
endmodule
