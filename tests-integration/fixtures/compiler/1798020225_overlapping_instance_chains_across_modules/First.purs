module First where

import Class (class K)

data A = A

instance K A Int where
  k _ _ = 0
else instance K A b where
  k _ _ = 1
