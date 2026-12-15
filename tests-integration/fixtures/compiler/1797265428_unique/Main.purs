module Main where

import Iris.Unique (Key, unique)
import Keys as Keys
import Public as Public

first :: Key Int
first = unique

exported :: Key Int
exported = Public.first

keys = { first, alias: Keys.first, other: Keys.second, exported }
