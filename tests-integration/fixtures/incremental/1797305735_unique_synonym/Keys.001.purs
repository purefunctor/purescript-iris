module Keys where

import Iris.Unique (Key, class Unique, unique)

type Factory = Int -> Key Int

make :: Unique Int => Factory
make _ = unique
