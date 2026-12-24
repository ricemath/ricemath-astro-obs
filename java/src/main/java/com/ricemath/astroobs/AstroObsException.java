package com.ricemath.astroobs;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** Unchecked C library error. Numbers are valid only when their bit in set is present.
 * Unsigned C integer fields retain their bits in Java longs.
 */
public final class AstroObsException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The C error categories. */
    public enum Kind {
        /** Successful C status, for the decoding helper only. */ OK,
        /** Input outside its allowed domain. */ INVALID_INPUT,
        /** Valid inputs have no finite result. */ NO_VALUE,
        /** C received a null pointer. */ NULL_POINTER,
        /** A panic was contained by C. */ PANIC,
        /** Unrecognised C error. */ UNKNOWN_ERROR,
        /** A measured output is not available. */ UNAVAILABLE;

        static Kind fromCode(int code) {
            return switch (code & 255) {
                case 0 -> OK;
                case 1 -> INVALID_INPUT;
                case 2 -> NO_VALUE;
                case 3 -> NULL_POINTER;
                case 4 -> PANIC;
                default -> UNKNOWN_ERROR;
            };
        }
    }

    /** C detail field.
     * @serial kind copied from the C detail. */
    private final Kind kind;
    /** C detail field.
     * @serial argument copied from the C detail. */
    private final int argument;
    /** C detail field.
     * @serial set copied from the C detail. */
    private final int set;
    /** C detail field.
     * @serial expected copied from the C detail. */
    private final long expected;
    /** C detail field.
     * @serial found copied from the C detail. */
    private final long found;
    /** C detail field.
     * @serial index copied from the C detail. */
    private final long index;
    /** C detail field.
     * @serial expectedValue copied from the C detail. */
    private final double expectedValue;
    /** C detail field.
     * @serial foundValue copied from the C detail. */
    private final double foundValue;
    /** C detail field.
     * @serial field copied from the C detail. */
    private final String field;
    /** C detail field.
     * @serial reason copied from the C detail. */
    private final String reason;

    AstroObsException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        argument = -1;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0.0;
        foundValue = 0.0;
        this.field = field;
        this.reason = reason;
    }

    AstroObsException(MemorySegment detail) {
        super(Kind.fromCode(detail.get(ValueLayout.JAVA_INT, 0)) + ": "
            + detail.getString(48) + ": " + detail.getString(80));
        kind = Kind.fromCode(detail.get(ValueLayout.JAVA_INT, 0));
        argument = detail.get(ValueLayout.JAVA_INT, 0) / 256 - 1;
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    /** Return the error category.
     * @return error category
     */
    public Kind kind() { return kind; }

    /** Return the zero-based C argument position, or -1 when absent.
     * @return zero-based C argument position, or -1 when absent
     */
    public int argument() { return argument; }

    /** Return the validity bits: expected=1, found=2, index=4, expectedValue=8, foundValue=16.
     * @return validity bits: expected=1, found=2, index=4, expectedValue=8, foundValue=16
     */
    public int set() { return set; }

    /** Return the expected count, valid when set has bit 1.
     * @return expected count, valid when set has bit 1
     */
    public long expected() { return expected; }

    /** Return the found count, valid when set has bit 2.
     * @return found count, valid when set has bit 2
     */
    public long found() { return found; }

    /** Return the element index, valid when set has bit 4.
     * @return element index, valid when set has bit 4
     */
    public long index() { return index; }

    /** Return the expected number, valid when set has bit 8.
     * @return expected number, valid when set has bit 8
     */
    public double expectedValue() { return expectedValue; }

    /** Return the found number, valid when set has bit 16.
     * @return found number, valid when set has bit 16
     */
    public double foundValue() { return foundValue; }

    /** Return the core input field name.
     * @return core input field name
     */
    public String field() { return field; }

    /** Return the core explanation.
     * @return core explanation
     */
    public String reason() { return reason; }

}
