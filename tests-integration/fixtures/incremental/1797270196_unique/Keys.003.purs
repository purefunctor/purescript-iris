module Keys where

import Iris.Unique (Key, class Unique, unique)

first :: Key String
first = unique @String
