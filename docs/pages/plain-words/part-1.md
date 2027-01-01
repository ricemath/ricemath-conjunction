# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### pc_orientation_bounds

**In plain words:** Finds the lowest and the highest chance of a hit when the shape of the uncertainty stays the same but its direction is not known. Use it when you do not know which way the error points.

### pc_max_major_axis

**In plain words:** Finds the worst chance of a hit when only the length of the long side of the uncertainty is in doubt. Use it when the short side is well measured, as with a good tracking fix.

### pc_max_orientation_scale

**In plain words:** Finds the worst chance of a hit when both the direction and the size of the uncertainty are in doubt. Use it for the most cautious check, when you trust little about the error data.

### pc_small_radius_scaled

**In plain words:** Answers how the chance of a hit changes if the uncertainty becomes bigger or smaller by a set factor. Use it to test a "what if the data is worse" case for a small object.

### pc_dilution_scales

**In plain words:** Finds the smallest and the largest factor for the uncertainty at which the chance of a hit reaches your alarm level. Use it to learn how wrong the error data can be before you must act.

### rtn_frame

**In plain words:** Gives three directions fixed to one object: straight away from the centre, along its path, and sideways to its orbit. Use it when an error is given as along-track or cross-track, as in a data message.

### cov_rtn_to_inertial

**In plain words:** Converts an error table from the object's own three directions to the fixed directions of the space frame. Use it when you must combine data from different objects in one common frame.

### cov_inertial_to_rtn

**In plain words:** Converts an error table from the fixed space frame to the object's own directions. Use it to read which way the error is largest, such as along the path, for a report.

### encounter_plane_rtn

**In plain words:** Builds the flat view of a close pass of two objects when each one gives its error table in its own directions. Use it when both data sets come as along-track and cross-track errors.

### relative_state_rtn

**In plain words:** Gives where the second object is and how fast it moves, as seen from the first object and in its directions. Use it to say that the other one is above, ahead or beside you.

### miss_vector_rtn

**In plain words:** Gives the line from the first object to the second at the moment they are closest, in the directions of the first object. Use it to see on which side the near miss happens.

### normal_upper_tail

**In plain words:** Answers how likely it is that a bell-curve value ends up above a given limit. Use it for rare cases far on the high side, where one minus a big number would lose the digits.

### normal_upper_quantile

**In plain words:** Finds the limit that a bell-curve value passes with a chance you choose. Use it when you know the chance of exceeding that you accept, such as one in a thousand, and need the limit.

### normal_quantile

**In plain words:** Finds the limit below which a bell-curve value stays with a chance you choose. Use it when you know the share of cases you want covered, such as ninety-five in a hundred, and need the limit.

### ellipsoid_entry_exit

**In plain words:** Finds the two moments when a straight path goes into and out of an egg-shaped safety zone. Use it when the zone is longer in one direction, and you need the start and the end of the risk.

### ellipsoid_duration

**In plain words:** Tells you for how long a straight path stays inside an egg-shaped safety zone, and gives zero if it misses. Use it when you need only the length of the risk time, not its start.
