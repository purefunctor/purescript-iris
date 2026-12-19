module Main where

import Remote (Remote(..))
import Remote as A
import Other as A
import Remote as R

data Local = Declined | Accepted

local :: Local
local = ?result
--      .   ^

remote :: Remote
remote = ?result
--       .  ^
