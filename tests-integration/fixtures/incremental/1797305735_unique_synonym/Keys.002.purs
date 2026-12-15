module Keys where

import Iris.Unique (Key, class Unique, unique)

type Factory = Key Int

make :: Unique Int => Factory
make = unique
