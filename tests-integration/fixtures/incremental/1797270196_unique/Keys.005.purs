module Keys where

import Iris.Unique (Key, class Unique, unique)

extra :: Key Int
extra = unique

first :: Key Int
first = unique @Int
