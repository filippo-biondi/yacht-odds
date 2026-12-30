import { mount } from 'svelte';
import App from './App.svelte';
import './offline';
import '@fontsource-variable/fraunces';
import './theme.css';

mount(App, { target: document.getElementById('app')! });
