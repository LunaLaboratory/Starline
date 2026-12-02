// starail-engine test262 prelude: temporalHelpers.js
//
// Clean-room compatibility surface for the upstream Test262 TemporalHelpers
// harness include. Only the assertion helper names are provided; no Temporal
// builtins are installed or faked here. Helpers compare observable fields on
// the value they are given so they work once the proposal is implemented and,
// importantly, never turn a missing-Temporal failure into a silent pass.
(function () {
  function fail(message) { throw new Test262Error(message); }

  function assertFields(label, names) {
    return function (obj) {
      var expected = Array.prototype.slice.call(arguments, 1);
      if (obj === null || (typeof obj !== 'object' && typeof obj !== 'function')) {
        fail(label + ' must be an object');
      }
      for (var i = 0; i < names.length; i++) {
        if (expected[i] !== undefined) {
          assert.sameValue(obj[names[i]], expected[i], label + '.' + names[i]);
        }
      }
    };
  }

  var dateNames = ['year', 'month', 'monthCode', 'day', 'era', 'eraYear', 'calendar'];
  var dateTimeNames = dateNames.concat(['hour', 'minute', 'second', 'millisecond',
                                        'microsecond', 'nanosecond']);
  var durationNames = ['years', 'months', 'weeks', 'days', 'hours', 'minutes',
                       'seconds', 'milliseconds', 'microseconds', 'nanoseconds'];
  var timeNames = ['hour', 'minute', 'second', 'millisecond', 'microsecond', 'nanosecond'];

  var TH = {
    assertDuration: assertFields('Duration', durationNames),
    assertDurationLike: assertFields('DurationLike', durationNames),
    assertPlainDate: assertFields('PlainDate', dateNames),
    assertPlainDateTime: assertFields('PlainDateTime', dateTimeNames),
    assertPlainTime: assertFields('PlainTime', timeNames),
    assertPlainYearMonth: assertFields('PlainYearMonth', dateNames),
    assertPlainMonthDay: assertFields('PlainMonthDay', dateNames),
    assertInstant: assertFields('Instant', ['epochNanoseconds']),
    assertZonedDateTime: assertFields('ZonedDateTime', dateTimeNames.concat(['timeZone'])),
    assertTemporalObject: function (obj) {
      if (obj === null || (typeof obj !== 'object' && typeof obj !== 'function')) {
        fail('Expected a Temporal object');
      }
    },
    checkCalendar: function (obj, calendar) {
      assert.sameValue(obj.calendar, calendar, 'calendar');
    },
    checkCalendarValue: function (obj, calendar) {
      assert.sameValue(obj.calendar, calendar, 'calendar');
    },
    wrapCalendar: function (calendar) { return { calendar: calendar }; },
    assertLiteralValues: function () {
      for (var i = 0; i < arguments.length; i += 2) {
        assert.sameValue(arguments[i], arguments[i + 1], 'literal value');
      }
    }
  };

  globalThis.TemporalHelpers = TH;
  globalThis.temporalHelpers = TH;
})();
