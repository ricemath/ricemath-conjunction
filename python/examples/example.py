# Copyright (c) 2026 Kevin J. Rice
"""Print the C example's results using km, seconds and km-squared covariances."""

import sys

import pyrmathconjunction as rc

s1 = rc.State((7000, 0, 0), (0, 7.5, 0))
s2 = rc.State((7000.1, 0.5, -0.2), (0, -7.4, 0.3))
c = rc.Cov3(1, 0, 0, 1, 0, 1)
e = rc.Encounter(0.5, 0, 1, 0, 1)
a = rc.closest_approach(s1, s2)
sys.stdout.write(f"closest_approach: {a.t:.12g} {a.miss:.12g} {a.speed:.12g}\n")
plane = rc.encounter_plane(s1, s2, c, c)
sys.stdout.write(
    f"encounter_plane: {plane.xm:.12g} {plane.zm:.12g} "
    f"{plane.sxx:.12g} {plane.sxz:.12g} {plane.szz:.12g}\n"
)
frame = rc.rtn_frame(s1)
sys.stdout.write(
    f"rtn_frame y: {frame.y[0]:.12g} {frame.y[1]:.12g} {frame.y[2]:.12g}\n"
)
sys.stdout.write(f"pc_foster: {rc.pc_foster(e, 0.3):.12g}\n")
sys.stdout.write(f"pc_chan: {rc.pc_chan(e, 0.3):.12g}\n")
sys.stdout.write(f"pc_equal_area_square: {rc.pc_equal_area_square(e, 0.3):.12g}\n")
maximum = rc.pc_max_small_radius(e, 0.3)
sys.stdout.write(f"pc_max_small_radius: {maximum.pc:.12g} {maximum.k:.12g}\n")
sys.stdout.write(f"pc_foster_f32: {rc.pc_foster_f32(e, 0.3):.6g}\n")
try:
    rc.pc_foster(e, 0)
except rc.InvalidInputError as error:
    sys.stdout.write(
        f"error: {error.status} {error.kind} {error.kind_name} {error.position} {error.name}\n"
    )
