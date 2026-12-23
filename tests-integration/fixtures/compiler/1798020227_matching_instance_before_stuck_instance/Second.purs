module Second where

import Class (class K)

data B = B

instance K a B Int where
  k _ _ _ = 1
