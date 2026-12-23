module First where

import Class (class K)

data A = A

instance K A b Int where
  k _ _ _ = 0
