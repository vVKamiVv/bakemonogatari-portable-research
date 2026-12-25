// SPDX-License-Identifier: MPL-2.0
// Decompile every function to <outdir>/all.c and map EBOOT file offsets to addresses.
// Usage (headless postScript): DumpAll.java <outdir> [hex file offsets...]
//@category Bake
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;

import java.io.File;
import java.io.PrintWriter;

public class DumpAll extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        File out = new File(args[0]);
        out.mkdirs();
        try (PrintWriter w = new PrintWriter(new File(out, "addrs.txt"), "UTF-8")) {
            w.println("image base " + currentProgram.getImageBase());
            for (int i = 1; i < args.length; i++) {
                long off = Long.decode(args[i]);
                for (Address a : currentProgram.getMemory().locateAddressesForFileOffset(off)) {
                    w.print("fileoff " + args[i] + " -> " + a + " refs:");
                    for (Reference r : getReferencesTo(a)) {
                        Function f = getFunctionContaining(r.getFromAddress());
                        w.print(" " + r.getFromAddress() + "(" + (f == null ? "?" : f.getName()) + ")");
                    }
                    w.println();
                }
            }
        }
        DecompInterface d = new DecompInterface();
        d.openProgram(currentProgram);
        int n = 0;
        try (PrintWriter w = new PrintWriter(new File(out, "all.c"), "UTF-8")) {
            for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
                if (monitor.isCancelled()) break;
                DecompileResults r = d.decompileFunction(f, 60, monitor);
                w.println("// FUNC " + f.getName() + " @ " + f.getEntryPoint());
                w.println(r.decompileCompleted() ? r.getDecompiledFunction().getC() : "// decompile failed: " + r.getErrorMessage());
                n++;
            }
        }
        println("decompiled " + n + " functions");
    }
}
