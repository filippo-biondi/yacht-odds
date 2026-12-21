import { mount } from 'svelte';
import App from './App.svelte';
import '@fontsource-variable/fraunces';
import './theme.css';

mount(App, { target: document.getElementById('app')! });
