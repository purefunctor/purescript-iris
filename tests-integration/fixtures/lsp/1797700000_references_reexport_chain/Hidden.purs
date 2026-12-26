module Hidden where

import Middle hiding (chained)

chained = 2

useLocal = chained
