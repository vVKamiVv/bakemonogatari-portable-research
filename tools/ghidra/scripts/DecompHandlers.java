// SPDX-License-Identifier: MPL-2.0
// Decompile every entry of a function-pointer table (e.g. the scene opcode handlers),
// creating functions at targets Ghidra did not recognise. One block per table index.
// Usage (headless postScript): DecompHandlers.java <out.c> <table address hex> <count>
//@category Bake
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;

import java.io.File;
import java.io.PrintWriter;
import java.util.HashMap;
import java.util.Map;

public class DecompHandlers extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        Address table = toAddr(Long.decode(args[1]));
        int count = Integer.decode(args[2]);
        DecompInterface d = new DecompInterface();
        d.openProgram(currentProgram);
        Map<Address, String> done = new HashMap<>();
        try (PrintWriter w = new PrintWriter(new File(args[0]), "UTF-8")) {
            for (int i = 0; i < count; i++) {
                Address target = toAddr(getInt(table.add(i * 4L)) & 0xffffffffL);
                w.printf("// OPCODE 0x%02x -> %s%n", i, target);
                if (target.getOffset() == 0) { w.println("// (null)\n"); continue; }
                if (done.containsKey(target)) { w.println("// same handler as " + done.get(target) + "\n"); continue; }
                done.put(target, String.format("0x%02x", i));
                Function f = getFunctionAt(target);
                if (f == null) {
                    disassemble(target);
                    f = createFunction(target, String.format("scene_op_%02x", i));
                }
                if (f == null) { w.println("// could not create function\n"); continue; }
                DecompileResults r = d.decompileFunction(f, 60, monitor);
                w.println(r.decompileCompleted() ? r.getDecompiledFunction().getC() : "// decompile failed: " + r.getErrorMessage());
            }
        }
    }
}
