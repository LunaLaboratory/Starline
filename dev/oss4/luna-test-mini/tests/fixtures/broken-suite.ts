/**
 * Fixture: a collect-time (module import) failure. The file throws at import
 * time, which maps to exit code 2.
 */

throw new Error("boom: this fixture fails at import time");
