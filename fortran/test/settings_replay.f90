! Settings binding smoke and replay checks; extended below with the header coverage.
program settings_replay
  use, intrinsic :: iso_c_binding
  use ricemath_astro_obs
  implicit none
  type(astroobs_settings), target :: settings
  integer(c_int32_t) :: status
  call settings_default(settings, status)
  if (status /= astroobs_ok) error stop 'settings_default'
end program settings_replay
