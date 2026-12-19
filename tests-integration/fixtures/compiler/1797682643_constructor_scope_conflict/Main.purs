module Main where

import Remote (Remote(..))
import Remote as R

data Local = Declined Int

describe :: Remote -> Int
describe remote = case remote of
  Declined _ -> 1

local :: Local
local = Declined 2

qualified :: Remote
qualified = R.Declined "remote"
