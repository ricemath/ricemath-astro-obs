function [out, err] = ricemath_astroobs_call(outputs, name, varargin)
    % ricemath_astroobs_call  Call the gateway with the public output count.
    % Inputs: requested output count, function name, and real double/single arrays.
    % Outputs: result and [] on success; [] and C error details on failure.
    % Errors: one-output calls throw ricemath:astroobs:<kind name> on a C status.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_astroobs_mex(name, varargin{:});
    if isempty(err)
        return
    end
    if strcmp(err.kind_name, 'invalid_input')
        err.message = sprintf('invalid input %s: %s', err.field, err.reason);
    else
        err.message = sprintf('%s: %s', strrep(err.kind_name, '_', ' '), err.reason);
    end
    if outputs < 2
        error(['ricemath:astroobs:' err.kind_name], '%s', err.message);
    end
end
