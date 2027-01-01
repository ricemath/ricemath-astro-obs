# Overflow in the combined standard deviation

- An uncertainty whose variance sum overflowed to NaN no longer gives a standard deviation of 0: the sum is now scaled by the largest |slope * deviation|, so the true value is returned (previously 0 was returned).
