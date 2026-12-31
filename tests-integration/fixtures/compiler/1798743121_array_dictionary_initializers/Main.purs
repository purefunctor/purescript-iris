module Main where

import Prelude

type Rows = Array { items :: Array Int }

describe :: Rows -> String
describe = show

same :: Rows -> Rows -> Boolean
same = eq
