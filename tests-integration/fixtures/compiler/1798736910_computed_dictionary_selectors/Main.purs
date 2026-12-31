module Main where

import Prelude

import Library (Tagged)

type Week =
  { mon :: Int, tue :: Int, wed :: Int, thu :: Int, fri :: Int, sat :: Int, sun :: Int }

describe :: Week -> String
describe = show

same :: Week -> Week -> Boolean
same = eq

order :: Week -> Week -> Ordering
order = compare

shared :: { describe :: Week -> String }
shared = { describe: show }

strict :: Tagged Int -> String
strict = show
