module First where

import Class (class C)

data A = A

instance C A b Int where
  c _ _ = 0
