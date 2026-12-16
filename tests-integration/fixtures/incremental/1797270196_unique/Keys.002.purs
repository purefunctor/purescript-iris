module Keys where

import Iris.Unique (Key, class Unique, unique)

first :: Key Int
first = unique @String
