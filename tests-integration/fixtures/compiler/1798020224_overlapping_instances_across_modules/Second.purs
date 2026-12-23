module Second where

import Class (class C)

data B = B

instance C a B String where
  c _ _ = ""
