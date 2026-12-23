module Second where

import Class (class K)

data B = B

instance K Int B where
  k _ _ = 2
else instance K a B where
  k _ _ = 3
