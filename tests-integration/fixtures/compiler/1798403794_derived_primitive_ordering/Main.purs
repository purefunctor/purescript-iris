module Main where

import Prelude

import Keys (Flag, Key, NestedFlag, NestedReverse, ReverseKey)

after :: Key -> Key -> Boolean
after left right = left > right

before :: Flag -> Flag -> Boolean
before left right = left < right

earlier :: Key -> Key -> Key
earlier left right = min left right

afterDescending :: ReverseKey -> ReverseKey -> Boolean
afterDescending left right = left > right

afterFlag :: NestedFlag -> NestedFlag -> Boolean
afterFlag left right = left > right

afterReverse :: NestedReverse -> NestedReverse -> Boolean
afterReverse left right = left > right
