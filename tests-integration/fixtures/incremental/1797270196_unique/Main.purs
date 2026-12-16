module Main where

import Iris.Unique (Key, unique)
import Public as Public

first :: Key Int
first = unique

exported :: Key Int
exported = Public.first
